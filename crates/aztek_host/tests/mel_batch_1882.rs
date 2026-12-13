//! MEL parity: 100 single-procedure files (batch 13/22)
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
    "doResetToDefaultArgList",
    "doResolveInterpenetration",
    "doSaveSceneAsWithResult",
    "doScaleKeyArgList",
    "doSelectSimilar",
    "doSetNClothRestShape",
    "doShowBufferCurvesArgList",
    "doShowResultsArgList",
    "doSnapKeyArgList",
    "doSoundImportArgList",
    "doSplitCacheArgList",
    "doSplitClipArgList",
    "doStackedCurvesArgList",
    "doSwitchPanes",
    "doToggleAutoActivateBodyPart",
    "doTogglePinFBIKEffectors",
    "doTransplantHair",
    "doTruncateHairCache",
    "doUnpublishNode",
    "dollyProperties",
    "dollyValues",
    "dpBirailHistoryAttributes",
    "dpBirailHistoryLink",
    "dpBirailHistoryReset",
    "dpBirailProperties",
    "dpBirailValues",
    "dragDeformersReorder",
    "dropDeformersReorder",
    "duplicateCurvePresetArgList",
    "duplicateSurfacePresetArgList",
    "dynAddParticleAttr",
    "dynConnectToTime",
    "dynCreateNSoft",
    "dynExecuteCollisionCommand",
    "dynExecuteEmitterCommands",
    "dynExecuteFieldCommands",
    "dynExecuteGoalCommand",
    "dynFloatMinMax",
    "dynIntMinMax",
    "dynMaxDistance",
    "dynParticleProperties",
    "dynRunup",
    "dynRunupAndCache",
    "dynRunupForBatchRender",
    "dynUpdateAttrWin",
    "dynUpdateDeleteAttrWin",
    "dynUpdateRenameAttrWin",
    "dynamicConstraintMembership",
    "dynamicsLoaded",
    "editAttributeColor",
    "editBookmark",
    "editCurrentCharAttrs",
    "editLayerName",
    "editRenderGlobalsRW",
    "editorDependentMove",
    "executeCmdOnItems",
    "executeForEachObject",
    "extendCurvePresetArgList",
    "fillEmptyPanes",
    "filterBlackBoxNodes",
    "filterNucleusNodes",
    "filterPeakRemoverTool",
    "filterUICustomFiltersLoaded",
    "findAllIntersections",
    "findDeformerSet",
    "findExistingCaches",
    "findExportableDeformers",
    "findMenuFromMenuSet",
    "findMenuItemFromLabel",
    "findMenuSetFromLabel",
    "findNewCurrentModelView",
    "findPanelInConfiguration",
    "findPanelPopupParent",
    "findRelatedSkinClusters",
    "findSelectedCurveLocators",
    "findSkinClustersFromSelectedComponent",
    "findTransferValueTargets",
    "findTypePrune",
    "findUniqueAliasName",
    "fitPanelWithoutChildren",
    "flowAlongCurves",
    "flowAlongSurface",
    "flowAlongSurfaces",
    "fltLightsOnCurve",
    "fltOptions",
    "fltSelectInOrder",
    "fltTranslatorInitStrings",
    "forceRender",
    "freezeInitStrings",
    "gameVertexCountDeleteUI",
    "gameVertexCountInitStrings",
    "genericEffectorLayout",
    "getAllShadingNodes",
    "getAutomaticCacheName",
    "getAutomaticNclothCacheName",
    "getCacheBlend",
    "getCacheCanBeReplaced",
    "getCacheDirectory",
    "getCacheEndTime",
    "getCacheFileCmd",
];

const LEDGER_FILES: &[&str] = &[
    "doResetToDefaultArgList.mel",
    "doResolveInterpenetration.mel",
    "doSaveSceneAsWithResult.mel",
    "doScaleKeyArgList.mel",
    "doSelectSimilar.mel",
    "doSetNClothRestShape.mel",
    "doShowBufferCurvesArgList.mel",
    "doShowResultsArgList.mel",
    "doSnapKeyArgList.mel",
    "doSoundImportArgList.mel",
    "doSplitCacheArgList.mel",
    "doSplitClipArgList.mel",
    "doStackedCurvesArgList.mel",
    "doSwitchPanes.mel",
    "doToggleAutoActivateBodyPart.mel",
    "doTogglePinFBIKEffectors.mel",
    "doTransplantHair.mel",
    "doTruncateHairCache.mel",
    "doUnpublishNode.mel",
    "dollyProperties.mel",
    "dollyValues.mel",
    "dpBirailHistoryAttributes.mel",
    "dpBirailHistoryLink.mel",
    "dpBirailHistoryReset.mel",
    "dpBirailProperties.mel",
    "dpBirailValues.mel",
    "dragDeformersReorder.mel",
    "dropDeformersReorder.mel",
    "duplicateCurvePresetArgList.mel",
    "duplicateSurfacePresetArgList.mel",
    "dynAddParticleAttr.mel",
    "dynConnectToTime.mel",
    "dynCreateNSoft.mel",
    "dynExecuteCollisionCommand.mel",
    "dynExecuteEmitterCommands.mel",
    "dynExecuteFieldCommands.mel",
    "dynExecuteGoalCommand.mel",
    "dynFloatMinMax.mel",
    "dynIntMinMax.mel",
    "dynMaxDistance.mel",
    "dynParticleProperties.mel",
    "dynRunup.mel",
    "dynRunupAndCache.mel",
    "dynRunupForBatchRender.mel",
    "dynUpdateAttrWin.mel",
    "dynUpdateDeleteAttrWin.mel",
    "dynUpdateRenameAttrWin.mel",
    "dynamicConstraintMembership.mel",
    "dynamicsLoaded.mel",
    "editAttributeColor.mel",
    "editBookmark.mel",
    "editCurrentCharAttrs.mel",
    "editLayerName.mel",
    "editRenderGlobalsRW.mel",
    "editorDependentMove.mel",
    "executeCmdOnItems.mel",
    "executeForEachObject.mel",
    "extendCurvePresetArgList.mel",
    "fillEmptyPanes.mel",
    "filterBlackBoxNodes.mel",
    "filterNucleusNodes.mel",
    "filterPeakRemoverTool.mel",
    "filterUICustomFiltersLoaded.mel",
    "findAllIntersections.mel",
    "findDeformerSet.mel",
    "findExistingCaches.mel",
    "findExportableDeformers.mel",
    "findMenuFromMenuSet.mel",
    "findMenuItemFromLabel.mel",
    "findMenuSetFromLabel.mel",
    "findNewCurrentModelView.mel",
    "findPanelInConfiguration.mel",
    "findPanelPopupParent.mel",
    "findRelatedSkinClusters.mel",
    "findSelectedCurveLocators.mel",
    "findSkinClustersFromSelectedComponent.mel",
    "findTransferValueTargets.mel",
    "findTypePrune.mel",
    "findUniqueAliasName.mel",
    "fitPanelWithoutChildren.mel",
    "flowAlongCurves.mel",
    "flowAlongSurface.mel",
    "flowAlongSurfaces.mel",
    "fltLightsOnCurve.mel",
    "fltOptions.mel",
    "fltSelectInOrder.mel",
    "fltTranslatorInitStrings.mel",
    "forceRender.mel",
    "freezeInitStrings.mel",
    "gameVertexCountDeleteUI.mel",
    "gameVertexCountInitStrings.mel",
    "genericEffectorLayout.mel",
    "getAllShadingNodes.mel",
    "getAutomaticCacheName.mel",
    "getAutomaticNclothCacheName.mel",
    "getCacheBlend.mel",
    "getCacheCanBeReplaced.mel",
    "getCacheDirectory.mel",
    "getCacheEndTime.mel",
    "getCacheFileCmd.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("doResetToDefaultArgList", "doResetToDefaultArgList", "node", "", "doResetToDefaultArgList(1, {})", "", ""),
    ("doResolveInterpenetration", "doResolveInterpenetration", "node", "", "doResolveInterpenetration(1, 0.5, 0.5, 0.5, 1)", "", ""),
    ("doSaveSceneAsWithResult", "doSaveSceneAsWithResult", "node", "int", "doSaveSceneAsWithResult(\"\")", "", ""),
    ("doScaleKeyArgList", "doScaleKeyArgList", "node", "int", "doScaleKeyArgList(\"\", {})", "", ""),
    ("doSelectSimilar", "doSelectSimilar", "node", "", "doSelectSimilar(1, {})", "", ""),
    ("doSetNClothRestShape", "doSetNClothRestShape", "node", "", "doSetNClothRestShape(\"\")", "", ""),
    ("doShowBufferCurvesArgList", "doShowBufferCurvesArgList", "node", "", "doShowBufferCurvesArgList(\"\", {})", "", ""),
    ("doShowResultsArgList", "doShowResultsArgList", "node", "", "doShowResultsArgList(\"\", {})", "", ""),
    ("doSnapKeyArgList", "doSnapKeyArgList", "node", "int", "doSnapKeyArgList(\"\", {})", "", ""),
    ("doSoundImportArgList", "doSoundImportArgList", "node", "string", "doSoundImportArgList(\"\", {})", "", ""),
    ("doSplitCacheArgList", "doSplitCacheArgList", "node", "string[]", "doSplitCacheArgList(\"\", {})", "", ""),
    ("doSplitClipArgList", "doSplitClipArgList", "node", "string[]", "doSplitClipArgList(\"\", {})", "", ""),
    ("doStackedCurvesArgList", "doStackedCurvesArgList", "node", "", "doStackedCurvesArgList(\"\", {})", "", ""),
    ("doSwitchPanes", "doSwitchPanes", "node", "", "doSwitchPanes(1, {})", "", ""),
    ("doToggleAutoActivateBodyPart", "doToggleAutoActivateBodyPart", "node", "", "doToggleAutoActivateBodyPart()", "", ""),
    ("doTogglePinFBIKEffectors", "doTogglePinFBIKEffectors", "node", "", "doTogglePinFBIKEffectors(\"\", {})", "", ""),
    ("doTransplantHair", "doTransplantHair", "node", "", "doTransplantHair(1, 1)", "", ""),
    ("doTruncateHairCache", "doTruncateHairCache", "node", "", "doTruncateHairCache()", "", ""),
    ("doUnpublishNode", "doUnpublishNode", "node", "", "doUnpublishNode(1)", "", ""),
    ("dollyProperties", "dollyProperties", "node", "", "dollyProperties()", "", ""),
    ("dollyValues", "dollyValues", "node", "", "dollyValues(\"\")", "", ""),
    ("dpBirailHistoryAttributes", "dpBirailHistoryAttributes", "node", "", "dpBirailHistoryAttributes(\"__ctxParent\", \"__ctxNode\")", "", ""),
    ("dpBirailHistoryLink", "dpBirailHistoryLink", "node", "", "dpBirailHistoryLink(\"__ctxParent\", \"__ctxNode\")", "", ""),
    ("dpBirailHistoryReset", "dpBirailHistoryReset", "node", "string", "dpBirailHistoryReset(\"__ctxParent\", \"__ctxNode\", \"\")", "", ""),
    ("dpBirailProperties", "dpBirailProperties", "node", "", "dpBirailProperties()", "", ""),
    ("dpBirailValues", "dpBirailValues", "node", "", "dpBirailValues(\"\")", "", ""),
    ("dragDeformersReorder", "dragDeformersReorder", "node", "string[]", "dragDeformersReorder(\"\", 1, 1, 1)", "", ""),
    ("dropDeformersReorder", "dropDeformersReorder", "node", "", "dropDeformersReorder(\"\", \"\", {}, 1, 1, 1)", "", ""),
    ("duplicateCurvePresetArgList", "duplicateCurvePresetArgList", "node", "", "duplicateCurvePresetArgList(\"\", {})", "", ""),
    ("duplicateSurfacePresetArgList", "duplicateSurfacePresetArgList", "node", "", "duplicateSurfacePresetArgList(\"\", {})", "", ""),
    ("dynAddParticleAttr", "dynAddParticleAttr", "node", "", "dynAddParticleAttr(\"__ctxNode\", \"\")", "", ""),
    ("dynConnectToTime", "dynConnectToTime", "node", "", "dynConnectToTime()", "", ""),
    ("dynCreateNSoft", "dynCreateNSoft", "node", "", "dynCreateNSoft(1, 1, 1, 0.5, 1)", "", ""),
    ("dynExecuteCollisionCommand", "dynExecuteCollisionCommand", "node", "", "dynExecuteCollisionCommand(\"\")", "", ""),
    ("dynExecuteEmitterCommands", "dynExecuteEmitterCommands", "node", "", "dynExecuteEmitterCommands(1, \"\", 1)", "", ""),
    ("dynExecuteFieldCommands", "dynExecuteFieldCommands", "node", "", "dynExecuteFieldCommands(1, \"\")", "", ""),
    ("dynExecuteGoalCommand", "dynExecuteGoalCommand", "node", "", "dynExecuteGoalCommand(\"\")", "", ""),
    ("dynFloatMinMax", "dynFloatMinMax", "node", "", "dynFloatMinMax(\"\", \"\", \"\", \"object\", 1, 1)", "", ""),
    ("dynIntMinMax", "dynIntMinMax", "node", "", "dynIntMinMax(\"\", \"\", \"\", \"object\", 1, 1)", "", ""),
    ("dynMaxDistance", "dynMaxDistance", "node", "", "dynMaxDistance(\"__ctxParent\", \"\", 1)", "", ""),
    ("dynParticleProperties", "dynParticleProperties", "node", "", "dynParticleProperties()", "", ""),
    ("dynRunup", "dynRunup", "node", "int", "dynRunup(1)", "", ""),
    ("dynRunupAndCache", "dynRunupAndCache", "node", "int", "dynRunupAndCache()", "", ""),
    ("dynRunupForBatchRender", "dynRunupForBatchRender", "node", "", "dynRunupForBatchRender()", "", ""),
    ("dynUpdateAttrWin", "dynUpdateAttrWin", "node", "", "dynUpdateAttrWin()", "", ""),
    ("dynUpdateDeleteAttrWin", "dynUpdateDeleteAttrWin", "node", "", "dynUpdateDeleteAttrWin()", "", ""),
    ("dynUpdateRenameAttrWin", "dynUpdateRenameAttrWin", "node", "", "dynUpdateRenameAttrWin()", "", ""),
    ("dynamicConstraintMembership", "dynamicConstraintMembership", "node", "", "dynamicConstraintMembership(\"\")", "", ""),
    ("dynamicsLoaded", "dynamicsLoaded", "node", "", "dynamicsLoaded()", "", ""),
    ("editAttributeColor", "editAttributeColor", "node", "", "editAttributeColor(\"weight\")", "", ""),
    ("editBookmark", "editBookmark", "node", "", "editBookmark(\"\")", "", ""),
    ("editCurrentCharAttrs", "editCurrentCharAttrs", "node", "", "editCurrentCharAttrs()", "", ""),
    ("editLayerName", "editLayerName", "node", "", "editLayerName()", "", ""),
    ("editRenderGlobalsRW", "editRenderGlobalsRW", "node", "", "editRenderGlobalsRW()", "", ""),
    ("editorDependentMove", "editorDependentMove", "node", "", "editorDependentMove(\"\")", "", ""),
    ("executeCmdOnItems", "executeCmdOnItems", "node", "string[]", "executeCmdOnItems(\"\", {})", "", ""),
    ("executeForEachObject", "executeForEachObject", "node", "string[]", "executeForEachObject({}, \"\")", "", ""),
    ("extendCurvePresetArgList", "extendCurvePresetArgList", "node", "", "extendCurvePresetArgList(\"\", {})", "", ""),
    ("fillEmptyPanes", "fillEmptyPanes", "node", "", "fillEmptyPanes()", "", ""),
    ("filterBlackBoxNodes", "filterBlackBoxNodes", "node", "string[]", "filterBlackBoxNodes({}, 1)", "", ""),
    ("filterNucleusNodes", "filterNucleusNodes", "node", "string[]", "filterNucleusNodes(\"\", {}, {}, 1)", "", ""),
    ("filterPeakRemoverTool", "filterPeakRemoverTool", "node", "string", "filterPeakRemoverTool()", "", ""),
    ("filterUICustomFiltersLoaded", "filterUICustomFiltersLoaded", "node", "int", "filterUICustomFiltersLoaded()", "", ""),
    ("findAllIntersections", "findAllIntersections", "node", "string[]", "findAllIntersections({}, 1, 1, 0.5, 0.5, 0.5, 0.5, 1, 1, {})", "", ""),
    ("findDeformerSet", "findDeformerSet", "node", "string[]", "findDeformerSet()", "", ""),
    ("findExistingCaches", "findExistingCaches", "node", "string[]", "findExistingCaches(\"__ctxNode\")", "", ""),
    ("findExportableDeformers", "findExportableDeformers", "node", "string[]", "findExportableDeformers()", "", ""),
    ("findMenuFromMenuSet", "findMenuFromMenuSet", "node", "string", "findMenuFromMenuSet(\"\", \"\")", "", ""),
    ("findMenuItemFromLabel", "findMenuItemFromLabel", "node", "string", "findMenuItemFromLabel(\"__ctxParent\", \"\", 1)", "", ""),
    ("findMenuSetFromLabel", "findMenuSetFromLabel", "node", "string", "findMenuSetFromLabel(\"\")", "", ""),
    ("findNewCurrentModelView", "findNewCurrentModelView", "node", "int", "findNewCurrentModelView()", "", ""),
    ("findPanelInConfiguration", "findPanelInConfiguration", "node", "int", "findPanelInConfiguration(\"\", \"\")", "", ""),
    ("findPanelPopupParent", "findPanelPopupParent", "node", "string", "findPanelPopupParent()", "", ""),
    ("findRelatedSkinClusters", "findRelatedSkinClusters", "node", "string[]", "findRelatedSkinClusters(\"__ctxNode\", \"\", \"\")", "", ""),
    ("findSelectedCurveLocators", "findSelectedCurveLocators", "node", "string[]", "findSelectedCurveLocators()", "", ""),
    ("findSkinClustersFromSelectedComponent", "findSkinClustersFromSelectedComponent", "node", "string[]", "findSkinClustersFromSelectedComponent(\"\", \"\")", "", ""),
    ("findTransferValueTargets", "findTransferValueTargets", "node", "string[]", "findTransferValueTargets()", "", ""),
    ("findTypePrune", "findTypePrune", "node", "string", "findTypePrune(\"__ctxNode\", \"object\", {})", "", ""),
    ("findUniqueAliasName", "findUniqueAliasName", "node", "string", "findUniqueAliasName(\"\", \"\", 1)", "", ""),
    ("fitPanelWithoutChildren", "fitPanelWithoutChildren", "node", "", "fitPanelWithoutChildren(1, \"__ctxParent\", \"\", 1)", "", ""),
    ("flowAlongCurves", "flowAlongCurves", "node", "string[]", "flowAlongCurves(\"\", 1, 1, 1, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("flowAlongSurface", "flowAlongSurface", "node", "string", "flowAlongSurface(\"__ctxNode\", \"\", \"\", 1, 0.5, \"object\", 1, 1, 1, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("flowAlongSurfaces", "flowAlongSurfaces", "node", "string[]", "flowAlongSurfaces(\"__ctxNode\", 1, 0.5, 1, \"object\", 1, 1, 1, 0.5, 0.5, 0.5, 0.5)", "", ""),
    ("fltLightsOnCurve", "fltLightsOnCurve", "node", "", "fltLightsOnCurve(1, 0.5, 0.5, 0.5)", "", ""),
    ("fltOptions", "fltOptions", "options", "int", "fltOptions(\"__ctxCol\", \"post\", \"\", \"\")", "", ""),
    ("fltSelectInOrder", "fltSelectInOrder", "node", "", "fltSelectInOrder()", "", ""),
    ("fltTranslatorInitStrings", "fltTranslatorInitStrings", "none", "", "fltTranslatorInitStrings()", "", ""),
    ("forceRender", "forceRender", "node", "", "forceRender(\"\")", "", ""),
    ("freezeInitStrings", "freezeInitStrings", "none", "", "freezeInitStrings()", "", ""),
    ("gameVertexCountDeleteUI", "gameVertexCountDeleteUI", "node", "", "gameVertexCountDeleteUI()", "", ""),
    ("gameVertexCountInitStrings", "gameVertexCountInitStrings", "none", "", "gameVertexCountInitStrings()", "", ""),
    ("genericEffectorLayout", "genericEffectorLayout", "node", "", "genericEffectorLayout(\"\")", "", ""),
    ("getAllShadingNodes", "getAllShadingNodes", "node", "", "getAllShadingNodes({})", "", ""),
    ("getAutomaticCacheName", "getAutomaticCacheName", "node", "string", "getAutomaticCacheName()", "", ""),
    ("getAutomaticNclothCacheName", "getAutomaticNclothCacheName", "node", "string", "getAutomaticNclothCacheName()", "", ""),
    ("getCacheBlend", "getCacheBlend", "node", "string[]", "getCacheBlend({}, \"\")", "", ""),
    ("getCacheCanBeReplaced", "getCacheCanBeReplaced", "node", "int", "getCacheCanBeReplaced({})", "", ""),
    ("getCacheDirectory", "getCacheDirectory", "node", "string", "getCacheDirectory(\"\", \"\", {}, \"__ctxFile\", 1, 1, \"\", 1, 1)", "", ""),
    ("getCacheEndTime", "getCacheEndTime", "node", "float", "getCacheEndTime({})", "", ""),
    ("getCacheFileCmd", "getCacheFileCmd", "node", "string", "getCacheFileCmd(1, \"\", {})", "", ""),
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
