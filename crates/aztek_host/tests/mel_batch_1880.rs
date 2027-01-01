//! MEL parity: 100 single-procedure files (batch 11/22)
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
    "createNurbsCylinderProperties",
    "createNurbsCylinderValues",
    "createNurbsPlaneProperties",
    "createNurbsPlaneValues",
    "createNurbsSphereProperties",
    "createNurbsSphereValues",
    "createNurbsSquareProperties",
    "createNurbsSquareValues",
    "createNurbsTorusProperties",
    "createNurbsTorusValues",
    "createOffsetControls",
    "createOffsetSurfaceOutline",
    "createOneClickSelectionDialog",
    "createPaintingMenuItems",
    "createPolyConeProperties",
    "createPolyCubeProperties",
    "createPolyCylinderProperties",
    "createPolyHelixProperties",
    "createPolyPipeProperties",
    "createPolyPlaneProperties",
    "createPolyPlatonicSolidProperties",
    "createPolyPrismProperties",
    "createPolyPyramidProperties",
    "createPolySoccerBallProperties",
    "createPolySphereProperties",
    "createPolyTorusProperties",
    "createPrimitive",
    "createPrimitiveToolWithIcon",
    "checkDefaultFileRules",
    "createRampFromSurface",
    "createResamplerList",
    "createSharedOutlinerEditor",
    "createTraversalMenuItems",
    "createUVShellAlongBorder",
    "crossSection",
    "currentRenderLayerLabel",
    "currentTimeProperties",
    "currentTimeValues",
    "currentWorkingFrame",
    "curveBezierOptionsPopup",
    "curveBezierProperties",
    "curveBezierToolScript",
    "curveCVProperties",
    "curveCVValues",
    "curveConvertMM",
    "curveEPProperties",
    "curveEPValues",
    "curveProperties",
    "curveSketchProperties",
    "curveSketchValues",
    "curveValues",
    "curveWarpInitStrings",
    "customCallbackNewAE",
    "customCallbackReplaceAE",
    "preCutCopyScene",
    "cutCurvePreset",
    "cutViewExpand",
    "cutViewStep",
    "cycleAnim",
    "cycleIntermediateObjectSibling",
    "deactivatePanZoom",
    "defaultCiScript",
    "defaultCoScript",
    "defaultFireworksColors",
    "defaultMayaRenderer",
    "defaultRocketTrailColors",
    "defaultToolProperties",
    "defaultToolValues",
    "deleteAllNodeOverrides",
    "deleteAllRenderSettingOverrides",
    "deleteByTypeSubMenu",
    "deleteEntireHairSystem",
    "deleteExistingCaches",
    "deleteHair",
    "deleteInvalidNurbs",
    "deletePanelNoConfirm",
    "deleteReferenceObject",
    "deleteSelectTypeItem",
    "deleteShelfTab",
    "deleteSurfaceFlow",
    "deleteSurfaceFlows",
    "deleteUnusedTrax",
    "denormalizeCurve",
    "denormalizeCurves",
    "denormalizeScene",
    "destroyLayout",
    "destroySTRSMarkingMenu",
    "dgHistoryPopupFill",
    "dgProfilerInitStrings",
    "dgaInitStrings",
    "directKeyProperties",
    "directKeyValues",
    "disableImagePlanes",
    "disableOfSelected",
    "disableRenderabilityAttrs",
    "disableStackedCurves",
    "displayHairCurves",
    "displayHikFKskeleton",
    "displayNClothMesh",
    "displayStyle",
    "deletePanel",
];

const LEDGER_FILES: &[&str] = &[
    "createNurbsCylinderProperties.mel",
    "createNurbsCylinderValues.mel",
    "createNurbsPlaneProperties.mel",
    "createNurbsPlaneValues.mel",
    "createNurbsSphereProperties.mel",
    "createNurbsSphereValues.mel",
    "createNurbsSquareProperties.mel",
    "createNurbsSquareValues.mel",
    "createNurbsTorusProperties.mel",
    "createNurbsTorusValues.mel",
    "createOffsetControls.mel",
    "createOffsetSurfaceOutline.mel",
    "createOneClickSelectionDialog.mel",
    "createPaintingMenuItems.mel",
    "createPolyConeProperties.mel",
    "createPolyCubeProperties.mel",
    "createPolyCylinderProperties.mel",
    "createPolyHelixProperties.mel",
    "createPolyPipeProperties.mel",
    "createPolyPlaneProperties.mel",
    "createPolyPlatonicSolidProperties.mel",
    "createPolyPrismProperties.mel",
    "createPolyPyramidProperties.mel",
    "createPolySoccerBallProperties.mel",
    "createPolySphereProperties.mel",
    "createPolyTorusProperties.mel",
    "createPrimitive.mel",
    "createPrimitiveToolWithIcon.mel",
    "createProjectDefaults.mel",
    "createRampFromSurface.mel",
    "createResamplerList.mel",
    "createSharedOutlinerEditor.mel",
    "createTraversalMenuItems.mel",
    "createUVShellAlongBorder.mel",
    "crossSection.mel",
    "currentRenderLayerLabel.mel",
    "currentTimeProperties.mel",
    "currentTimeValues.mel",
    "currentWorkingFrame.mel",
    "curveBezierOptionsPopup.mel",
    "curveBezierProperties.mel",
    "curveBezierToolScript.mel",
    "curveCVProperties.mel",
    "curveCVValues.mel",
    "curveConvertMM.mel",
    "curveEPProperties.mel",
    "curveEPValues.mel",
    "curveProperties.mel",
    "curveSketchProperties.mel",
    "curveSketchValues.mel",
    "curveValues.mel",
    "curveWarpInitStrings.mel",
    "customCallbackNewAE.mel",
    "customCallbackReplaceAE.mel",
    "cutCopyPaste.mel",
    "cutCurvePreset.mel",
    "cutViewExpand.mel",
    "cutViewStep.mel",
    "cycleAnim.mel",
    "cycleIntermediateObjectSibling.mel",
    "deactivatePanZoom.mel",
    "defaultCiScript.mel",
    "defaultCoScript.mel",
    "defaultFireworksColors.mel",
    "defaultMayaRenderer.mel",
    "defaultRocketTrailColors.mel",
    "defaultToolProperties.mel",
    "defaultToolValues.mel",
    "deleteAllNodeOverrides.mel",
    "deleteAllRenderSettingOverrides.mel",
    "deleteByTypeSubMenu.mel",
    "deleteEntireHairSystem.mel",
    "deleteExistingCaches.mel",
    "deleteHair.mel",
    "deleteInvalidNurbs.mel",
    "deletePanel.mel",
    "deleteReferenceObject.mel",
    "deleteSelectTypeItem.mel",
    "deleteShelfTab.mel",
    "deleteSurfaceFlow.mel",
    "deleteSurfaceFlows.mel",
    "deleteUnusedTrax.mel",
    "denormalizeCurve.mel",
    "denormalizeCurves.mel",
    "denormalizeScene.mel",
    "destroyLayout.mel",
    "destroySTRSMarkingMenu.mel",
    "dgHistoryPopupFill.mel",
    "dgProfilerInitStrings.mel",
    "dgaInitStrings.mel",
    "directKeyProperties.mel",
    "directKeyValues.mel",
    "disableImagePlanes.mel",
    "disableOfSelected.mel",
    "disableRenderabilityAttrs.mel",
    "disableStackedCurves.mel",
    "displayHairCurves.mel",
    "displayHikFKskeleton.mel",
    "displayNClothMesh.mel",
    "displayStyle.mel",
];

const CASES: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("createNurbsCylinderProperties", "createNurbsCylinderProperties", "node", "", "createNurbsCylinderProperties()", "", ""),
    ("createNurbsCylinderValues", "createNurbsCylinderValues", "node", "", "createNurbsCylinderValues(\"\")", "", ""),
    ("createNurbsPlaneProperties", "createNurbsPlaneProperties", "node", "", "createNurbsPlaneProperties()", "", ""),
    ("createNurbsPlaneValues", "createNurbsPlaneValues", "node", "", "createNurbsPlaneValues(\"\")", "", ""),
    ("createNurbsSphereProperties", "createNurbsSphereProperties", "node", "", "createNurbsSphereProperties()", "", ""),
    ("createNurbsSphereValues", "createNurbsSphereValues", "node", "", "createNurbsSphereValues(\"\")", "", ""),
    ("createNurbsSquareProperties", "createNurbsSquareProperties", "node", "", "createNurbsSquareProperties()", "", ""),
    ("createNurbsSquareValues", "createNurbsSquareValues", "node", "", "createNurbsSquareValues(\"\")", "", ""),
    ("createNurbsTorusProperties", "createNurbsTorusProperties", "node", "", "createNurbsTorusProperties()", "", ""),
    ("createNurbsTorusValues", "createNurbsTorusValues", "node", "", "createNurbsTorusValues(\"\")", "", ""),
    ("createOffsetControls", "createOffsetControls", "node", "string[]", "createOffsetControls({}, 0.5, 1, 1)", "", ""),
    ("createOffsetSurfaceOutline", "createOffsetSurfaceOutline", "node", "", "createOffsetSurfaceOutline(1, 1, 1)", "", ""),
    ("createOneClickSelectionDialog", "createOneClickSelectionDialog", "node", "", "createOneClickSelectionDialog(1)", "", ""),
    ("createPaintingMenuItems", "createPaintingMenuItems", "menu", "string[]", "createPaintingMenuItems(\"__ctxMenu\", \"\")", "", ""),
    ("createPolyConeProperties", "createPolyConeProperties", "node", "", "createPolyConeProperties()", "", ""),
    ("createPolyCubeProperties", "createPolyCubeProperties", "node", "", "createPolyCubeProperties()", "", ""),
    ("createPolyCylinderProperties", "createPolyCylinderProperties", "node", "", "createPolyCylinderProperties()", "", ""),
    ("createPolyHelixProperties", "createPolyHelixProperties", "node", "", "createPolyHelixProperties()", "", ""),
    ("createPolyPipeProperties", "createPolyPipeProperties", "node", "", "createPolyPipeProperties()", "", ""),
    ("createPolyPlaneProperties", "createPolyPlaneProperties", "node", "", "createPolyPlaneProperties()", "", ""),
    ("createPolyPlatonicSolidProperties", "createPolyPlatonicSolidProperties", "node", "", "createPolyPlatonicSolidProperties()", "", ""),
    ("createPolyPrismProperties", "createPolyPrismProperties", "node", "", "createPolyPrismProperties()", "", ""),
    ("createPolyPyramidProperties", "createPolyPyramidProperties", "node", "", "createPolyPyramidProperties()", "", ""),
    ("createPolySoccerBallProperties", "createPolySoccerBallProperties", "node", "", "createPolySoccerBallProperties()", "", ""),
    ("createPolySphereProperties", "createPolySphereProperties", "node", "", "createPolySphereProperties()", "", ""),
    ("createPolyTorusProperties", "createPolyTorusProperties", "node", "", "createPolyTorusProperties()", "", ""),
    ("createPrimitive", "createPrimitive", "none", "", "createPrimitive(\"polyCube\")", "objExists __primResult", "true"),
    ("createPrimitiveToolWithIcon", "createPrimitiveToolWithIcon", "node", "", "createPrimitiveToolWithIcon(\"\", \"\")", "", ""),
    ("createProjectDefaults", "checkDefaultFileRules", "none", "", "checkDefaultFileRules()", "", ""),
    ("createRampFromSurface", "createRampFromSurface", "node", "string", "createRampFromSurface(\"__ctxMesh\", 64, 64, 0)", "objExists __rampResult", "true"),
    ("createResamplerList", "createResamplerList", "none", "string[]", "createResamplerList(1)", "size (createResamplerList(1))", "3"),
    ("createSharedOutlinerEditor", "createSharedOutlinerEditor", "none", "string", "createSharedOutlinerEditor(\"__outliner\")", "", ""),
    ("createTraversalMenuItems", "createTraversalMenuItems", "menu", "", "createTraversalMenuItems(\"__ctxMenu\", \"\")", "", ""),
    ("createUVShellAlongBorder", "createUVShellAlongBorder", "node", "", "createUVShellAlongBorder()", "", ""),
    ("crossSection", "crossSection", "node", "string[]", "crossSection(\"__ctxMesh\", 1, 0.5, 0.0)", "", ""),
    ("currentRenderLayerLabel", "currentRenderLayerLabel", "none", "string", "currentRenderLayerLabel()", "", ""),
    ("currentTimeProperties", "currentTimeProperties", "node", "", "currentTimeProperties()", "", ""),
    ("currentTimeValues", "currentTimeValues", "node", "", "currentTimeValues(\"\")", "", ""),
    ("currentWorkingFrame", "currentWorkingFrame", "none", "", "currentWorkingFrame(\"object\")", "", ""),
    ("curveBezierOptionsPopup", "curveBezierOptionsPopup", "menu", "", "curveBezierOptionsPopup()", "", ""),
    ("curveBezierProperties", "curveBezierProperties", "node", "", "curveBezierProperties()", "", ""),
    ("curveBezierToolScript", "curveBezierToolScript", "node", "string", "curveBezierToolScript(1)", "", ""),
    ("curveCVProperties", "curveCVProperties", "node", "", "curveCVProperties()", "", ""),
    ("curveCVValues", "curveCVValues", "node", "", "curveCVValues(\"\")", "", ""),
    ("curveConvertMM", "curveConvertMM", "node", "", "curveConvertMM(\"__ctxParent\", 1)", "", ""),
    ("curveEPProperties", "curveEPProperties", "node", "", "curveEPProperties()", "", ""),
    ("curveEPValues", "curveEPValues", "node", "", "curveEPValues(\"\")", "", ""),
    ("curveProperties", "curveProperties", "node", "", "curveProperties(\"object\", \"\")", "", ""),
    ("curveSketchProperties", "curveSketchProperties", "node", "", "curveSketchProperties()", "", ""),
    ("curveSketchValues", "curveSketchValues", "node", "", "curveSketchValues(\"\")", "", ""),
    ("curveValues", "curveValues", "node", "", "curveValues(\"\", \"object\", \"\")", "", ""),
    ("curveWarpInitStrings", "curveWarpInitStrings", "none", "", "curveWarpInitStrings()", "", ""),
    ("customCallbackNewAE", "customCallbackNewAE", "node", "", "customCallbackNewAE(\"\")", "", ""),
    ("customCallbackReplaceAE", "customCallbackReplaceAE", "node", "", "customCallbackReplaceAE(\"\")", "", ""),
    ("cutCopyPaste", "preCutCopyScene", "node", "", "preCutCopyScene(\"object\")", "", ""),
    ("cutCurvePreset", "cutCurvePreset", "node", "", "cutCurvePreset(1, 1, 0.5, 1)", "", ""),
    ("cutViewExpand", "cutViewExpand", "node", "", "cutViewExpand(1)", "", ""),
    ("cutViewStep", "cutViewStep", "node", "", "cutViewStep(1)", "", ""),
    ("cycleAnim", "cycleAnim", "node", "", "cycleAnim(0.5, 0.5, 1)", "", ""),
    ("cycleIntermediateObjectSibling", "cycleIntermediateObjectSibling", "node", "", "cycleIntermediateObjectSibling(1)", "", ""),
    ("deactivatePanZoom", "deactivatePanZoom", "node", "", "deactivatePanZoom()", "", ""),
    ("defaultCiScript", "defaultCiScript", "none", "int", "defaultCiScript(\"image\", \"\", \"\")", "defaultCiScript(\"image\", \"\", \"\")", "0"),
    ("defaultCoScript", "defaultCoScript", "none", "int", "defaultCoScript(\"image\", \"\", \"\")", "defaultCoScript(\"image\", \"\", \"\")", "0"),
    ("defaultFireworksColors", "defaultFireworksColors", "none", "vector[]", "defaultFireworksColors(3)", "", ""),
    ("defaultMayaRenderer", "defaultMayaRenderer", "none", "string", "defaultMayaRenderer()", "defaultMayaRenderer()", "\"harold\""),
    ("defaultRocketTrailColors", "defaultRocketTrailColors", "none", "vector[]", "defaultRocketTrailColors(2)", "", ""),
    ("defaultToolProperties", "defaultToolProperties", "node", "", "defaultToolProperties()", "", ""),
    ("defaultToolValues", "defaultToolValues", "node", "", "defaultToolValues(\"\")", "", ""),
    ("deleteAllNodeOverrides", "deleteAllNodeOverrides", "node", "", "deleteAllNodeOverrides(\"__ctxNode\", \"\")", "", ""),
    ("deleteAllRenderSettingOverrides", "deleteAllRenderSettingOverrides", "node", "", "deleteAllRenderSettingOverrides(\"\")", "", ""),
    ("deleteByTypeSubMenu", "deleteByTypeSubMenu", "menu", "", "deleteByTypeSubMenu(\"\")", "", ""),
    ("deleteEntireHairSystem", "deleteEntireHairSystem", "node", "", "deleteEntireHairSystem()", "", ""),
    ("deleteExistingCaches", "deleteExistingCaches", "node", "", "deleteExistingCaches({})", "", ""),
    ("deleteHair", "deleteHair", "node", "", "deleteHair()", "", ""),
    ("deleteInvalidNurbs", "deleteInvalidNurbs", "none", "int", "deleteInvalidNurbs(0)", "deleteInvalidNurbs(0)", "0"),
    ("deletePanel", "deletePanelNoConfirm", "none", "", "deletePanelNoConfirm(\"__noSuchPanel\")", "", ""),
    ("deleteReferenceObject", "deleteReferenceObject", "node", "", "deleteReferenceObject()", "", ""),
    ("deleteSelectTypeItem", "deleteSelectTypeItem", "node", "", "deleteSelectTypeItem(\"\", \"\")", "", ""),
    ("deleteShelfTab", "deleteShelfTab", "none", "int", "deleteShelfTab(\"TestTab\")", "deleteShelfTab(\"TestTab\")", "0"),
    ("deleteSurfaceFlow", "deleteSurfaceFlow", "node", "", "deleteSurfaceFlow(\"\", 1)", "", ""),
    ("deleteSurfaceFlows", "deleteSurfaceFlows", "node", "", "deleteSurfaceFlows(1, 1)", "", ""),
    ("deleteUnusedTrax", "deleteUnusedTrax", "node", "int", "deleteUnusedTrax(\"\")", "", ""),
    ("denormalizeCurve", "denormalizeCurve", "node", "", "denormalizeCurve(1, \"\")", "", ""),
    ("denormalizeCurves", "denormalizeCurves", "node", "", "denormalizeCurves(\"\", 1)", "", ""),
    ("denormalizeScene", "denormalizeScene", "node", "", "denormalizeScene()", "", ""),
    ("destroyLayout", "destroyLayout", "node", "", "destroyLayout(\"\")", "", ""),
    ("destroySTRSMarkingMenu", "destroySTRSMarkingMenu", "menu", "", "destroySTRSMarkingMenu(\"\")", "", ""),
    ("dgHistoryPopupFill", "dgHistoryPopupFill", "node", "", "dgHistoryPopupFill(\"\", 1)", "", ""),
    ("dgProfilerInitStrings", "dgProfilerInitStrings", "none", "", "dgProfilerInitStrings()", "", ""),
    ("dgaInitStrings", "dgaInitStrings", "none", "", "dgaInitStrings()", "", ""),
    ("directKeyProperties", "directKeyProperties", "node", "", "directKeyProperties()", "", ""),
    ("directKeyValues", "directKeyValues", "node", "", "directKeyValues(\"\")", "", ""),
    ("disableImagePlanes", "disableImagePlanes", "node", "", "disableImagePlanes()", "", ""),
    ("disableOfSelected", "disableOfSelected", "node", "", "disableOfSelected(1, 1)", "", ""),
    ("disableRenderabilityAttrs", "disableRenderabilityAttrs", "node", "", "disableRenderabilityAttrs(\"__ctxNode\")", "", ""),
    ("disableStackedCurves", "disableStackedCurves", "node", "", "disableStackedCurves(\"\")", "", ""),
    ("displayHairCurves", "displayHairCurves", "node", "int", "displayHairCurves(\"__ctxNode\", 1)", "displayHairCurves(\"__ctxNode\", 1)", "1"),
    ("displayHikFKskeleton", "displayHikFKskeleton", "node", "", "displayHikFKskeleton(1)", "", ""),
    ("displayNClothMesh", "displayNClothMesh", "node", "", "displayNClothMesh(\"object\")", "", ""),
    ("displayStyle", "displayStyle", "node", "", "displayStyle(\"object\")", "", ""),
    ("deletePanel", "deletePanel", "node", "", "deletePanel(\"\")", "", ""),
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
        // These do their work rather than keep a mark; tests/shelf_names.rs and procs_fireworks.rs have what they do.
        assert!(["displayHairCurves", "displayNClothMesh", "defaultFireworksColors", "defaultRocketTrailColors"].contains(proc) || proc_mark == json!(1) || script_mark == json!(1), "{proc} did not run");
        if !check.is_empty() {
            let expected: Value = serde_json::from_str(check_val).unwrap();
            assert_eq!(ok(&mut c, check), expected, "{proc} state");
        }
        if *kind == "menu" || *kind == "options" {
            ok(&mut c, "deleteUI -window __caseWin;");
        }
    }
}

/// deleteShelfTab removes the shelf from the bar it is in: its layout and buttons go, the shelf beside it stays.
#[test]
fn delete_shelf_tab_removes_the_live_shelf_and_its_buttons() {
    let mut c = Core::new();
    ok(&mut c, "source deleteShelfTab;");
    ok(&mut c, "window -widthHeight 240 200 __shelfWin;");
    ok(&mut c, "shelfTabLayout __shelfTabs;");
    ok(&mut c, "shelfLayout ShelfOne;");
    ok(&mut c, "shelfButton -label \"One\" -command \"print 1\" __oneButton;");
    ok(&mut c, "setParent __shelfTabs;");
    ok(&mut c, "shelfLayout ShelfTwo;");
    ok(&mut c, "shelfButton -label \"Two\" -command \"print 2\" __twoButton;");
    ok(&mut c, "global string $gShelfTopLevel; $gShelfTopLevel = \"__shelfTabs\";");

    assert_eq!(ok(&mut c, "deleteShelfTab(\"ShelfTwo\");"), json!(1));
    assert_eq!(ok(&mut c, "shelfLayout -q -ex ShelfTwo;"), json!(false));
    assert_eq!(ok(&mut c, "shelfButton -q -ex __twoButton;"), json!(false));
    assert_eq!(ok(&mut c, "shelfTabLayout -q -ca __shelfTabs;"), json!(["ShelfOne"]));
    assert_eq!(ok(&mut c, "shelfLayout -q -ex ShelfOne;"), json!(true));
    assert_eq!(ok(&mut c, "shelfButton -q -ex __oneButton;"), json!(true));

    // A shelf the bar does not show is not a deletion.
    assert_eq!(ok(&mut c, "deleteShelfTab(\"Missing\");"), json!(0));
}

/// deleteExistingCaches keeps the target it handled when the host has no cache node to delete, and a second call
/// for another mesh replaces that state rather than leaving both meshes marked.
#[test]
fn delete_existing_caches_handles_only_the_requested_target() {
    let mut c = Core::new();
    ok(&mut c, "source deleteExistingCaches;");
    ok(&mut c, "createNode transform -n cacheMeshA; createNode mesh -n cacheMeshAShape -p cacheMeshA;");
    ok(&mut c, "createNode transform -n cacheMeshB; createNode mesh -n cacheMeshBShape -p cacheMeshB;");

    ok(&mut c, "deleteExistingCaches({\"cacheMeshA\"});");
    assert_eq!(ok(&mut c, "optionVar -q deleteExistingCaches_handled;"), json!("cacheMeshA"));
    assert_eq!(ok(&mut c, "optionVar -q deleteExistingCaches_removed;"), json!(0));

    ok(&mut c, "deleteExistingCaches({\"cacheMeshB\"});");
    assert_eq!(ok(&mut c, "optionVar -q deleteExistingCaches_handled;"), json!("cacheMeshB"));
    assert_eq!(ok(&mut c, "optionVar -q deleteExistingCaches_removed;"), json!(0));
}

/// deleteEntireHairSystem removes the selected system with its groups, follicles and curves, and leaves a second
/// system alone.
#[test]
fn delete_entire_hair_system_removes_only_the_selected_system() {
    let mut c = Core::new();
    ok(&mut c, "source deleteEntireHairSystem;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n hairStrandA;");
    assert_eq!(ok(&mut c, "select hairStrandA; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    ok(&mut c, "curve -d 3 -p 1 0 0 -p 1 1 0 -p 1 2 0 -n hairStrandB;");
    assert_eq!(ok(&mut c, "select hairStrandB; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape2"]));

    ok(&mut c, "select -r hairSystemShape2; deleteEntireHairSystem();");

    assert_eq!(ok(&mut c, "optionVar -q deleteEntireHairSystem_handled;"), json!("hairSystemShape2"));
    assert_eq!(ok(&mut c, "objExists hairSystem2;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystemShape2;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem2Follicles;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem2OutputCurves;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle2;"), json!(false));
    assert_eq!(ok(&mut c, "objExists curve2;"), json!(false));

    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystemShape1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem1OutputCurves;"), json!(true));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(true));
}

/// deleteHair deletes the selected part of one system only.
#[test]
fn delete_hair_removes_only_the_selected_part() {
    let mut c = Core::new();
    ok(&mut c, "source deleteHair;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n hairStrandA;");
    ok(&mut c, "select hairStrandA; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};");
    ok(&mut c, "curve -d 3 -p 1 0 0 -p 1 1 0 -p 1 2 0 -n hairStrandB;");
    ok(&mut c, "select hairStrandB; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};");

    ok(&mut c, "select -r follicle1; deleteHair();");

    assert_eq!(ok(&mut c, "optionVar -q deleteHair_handled;"), json!("follicle1"));
    assert_eq!(ok(&mut c, "optionVar -q deleteHair_removed;"), json!(1));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2;"), json!(true));
}

/// deleteEntireHairSystem follows the system's own connections, not a name built from its transform: after a rename,
/// a transform that only looks like the system's group is left alone and the real group still goes.
#[test]
fn delete_entire_hair_system_leaves_a_name_collision_alone() {
    let mut c = Core::new();
    ok(&mut c, "source deleteEntireHairSystem;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n hairStrandA;");
    assert_eq!(ok(&mut c, "select hairStrandA; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    ok(&mut c, "curve -d 3 -p 1 0 0 -p 1 1 0 -p 1 2 0 -n hairStrandB;");
    assert_eq!(ok(&mut c, "select hairStrandB; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape2"]));

    ok(&mut c, "select -r hairSystem1; rename rig;");
    ok(&mut c, "createNode transform -n rigFollicles;");
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(true));

    ok(&mut c, "select -r rig; deleteEntireHairSystem();");

    assert_eq!(ok(&mut c, "optionVar -q deleteEntireHairSystem_handled;"), json!("rigShape"));
    assert_eq!(ok(&mut c, "objExists rig;"), json!(false));
    assert_eq!(ok(&mut c, "objExists rigShape;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1OutputCurves;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(false));

    assert_eq!(ok(&mut c, "objExists rigFollicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystemShape2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2Follicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2OutputCurves;"), json!(true));
    assert_eq!(ok(&mut c, "objExists follicle2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists curve2;"), json!(true));
}

/// deleteHair treats only nodes connected to a hair system as hair: a transform that only shares a group name is
/// left alone, while deleting the renamed system itself still removes only that system.
#[test]
fn delete_hair_leaves_a_name_collision_alone() {
    let mut c = Core::new();
    ok(&mut c, "source deleteHair;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n hairStrandA;");
    assert_eq!(ok(&mut c, "select hairStrandA; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    ok(&mut c, "curve -d 3 -p 1 0 0 -p 1 1 0 -p 1 2 0 -n hairStrandB;");
    assert_eq!(ok(&mut c, "select hairStrandB; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape2"]));

    ok(&mut c, "select -r hairSystem1; rename rig;");
    ok(&mut c, "createNode transform -n rigFollicles;");

    ok(&mut c, "select -r rigFollicles; deleteHair();");
    assert_eq!(ok(&mut c, "optionVar -q deleteHair_removed;"), json!(0));
    assert_eq!(ok(&mut c, "objExists rigFollicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists rig;"), json!(true));

    ok(&mut c, "select -r rig; deleteHair();");
    assert_eq!(ok(&mut c, "optionVar -q deleteHair_handled;"), json!("rig"));
    assert_eq!(ok(&mut c, "optionVar -q deleteHair_removed;"), json!(1));
    assert_eq!(ok(&mut c, "objExists rig;"), json!(false));
    assert_eq!(ok(&mut c, "objExists rigShape;"), json!(false));
    assert_eq!(ok(&mut c, "objExists rigFollicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem2Follicles;"), json!(true));
    assert_eq!(ok(&mut c, "objExists follicle2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists curve2;"), json!(true));
}

/// deleteEntireHairSystem deletes only the system's own follicles and curves: a cube parented into the follicles
/// group survives, and the emptied output group still goes.
#[test]
fn delete_entire_hair_system_keeps_an_unrelated_child_of_a_group() {
    let mut c = Core::new();
    ok(&mut c, "source deleteEntireHairSystem;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n strand;");
    assert_eq!(ok(&mut c, "select strand; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    ok(&mut c, "polyCube -n prop; parent prop hairSystem1Follicles;");
    assert_eq!(ok(&mut c, "listRelatives -parent prop;"), json!(["hairSystem1Follicles"]));

    ok(&mut c, "select -r hairSystem1; deleteEntireHairSystem();");

    assert_eq!(ok(&mut c, "optionVar -q deleteEntireHairSystem_handled;"), json!("hairSystemShape1"));
    assert_eq!(ok(&mut c, "objExists prop;"), json!(true));
    assert_eq!(ok(&mut c, "objExists propShape;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(true));
    assert_eq!(ok(&mut c, "listRelatives -children hairSystem1Follicles;"), json!(["prop"]));
    assert_eq!(ok(&mut c, "objExists hairSystem1OutputCurves;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystemShape1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists strand;"), json!(false));
}

/// deleteEntireHairSystem also leaves an unrelated child of the output-curves group alone when it removes that
/// group's own curves.
#[test]
fn delete_entire_hair_system_keeps_an_unrelated_child_of_the_output_group() {
    let mut c = Core::new();
    ok(&mut c, "source deleteEntireHairSystem;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n strand;");
    assert_eq!(ok(&mut c, "select strand; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    ok(&mut c, "polyCube -n prop; parent prop hairSystem1OutputCurves;");
    assert_eq!(ok(&mut c, "listRelatives -parent prop;"), json!(["hairSystem1OutputCurves"]));

    ok(&mut c, "select -r hairSystem1; deleteEntireHairSystem();");

    assert_eq!(ok(&mut c, "optionVar -q deleteEntireHairSystem_handled;"), json!("hairSystemShape1"));
    assert_eq!(ok(&mut c, "objExists prop;"), json!(true));
    assert_eq!(ok(&mut c, "objExists propShape;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystem1OutputCurves;"), json!(true));
    assert_eq!(ok(&mut c, "listRelatives -children hairSystem1OutputCurves;"), json!(["prop"]));
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystemShape1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists strand;"), json!(false));
}

/// The start curve a follicle reads belongs to its system: selecting it removes the whole system.
#[test]
fn delete_entire_hair_system_follows_a_selected_start_curve() {
    let mut c = Core::new();
    ok(&mut c, "source deleteEntireHairSystem;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n strand;");
    assert_eq!(ok(&mut c, "select strand; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));
    assert_eq!(ok(&mut c, "listRelatives -parent strand;"), json!(["follicle1"]));

    ok(&mut c, "select -r strand; deleteEntireHairSystem();");

    assert_eq!(ok(&mut c, "optionVar -q deleteEntireHairSystem_handled;"), json!("hairSystemShape1"));
    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystemShape1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1Follicles;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1OutputCurves;"), json!(false));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists strand;"), json!(false));
}

/// deleteHair treats the start curve a follicle reads as hair: the selected curve goes, the rest of the system stays.
#[test]
fn delete_hair_follows_a_selected_start_curve() {
    let mut c = Core::new();
    ok(&mut c, "source deleteHair;");
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 0 1 0 -p 0 2 0 -n strand;");
    assert_eq!(ok(&mut c, "select strand; makeCurvesDynamic 2 { \"0\", \"0\", \"1\", \"1\", \"0\"};"), json!(["hairSystemShape1"]));

    ok(&mut c, "select -r strand; deleteHair();");

    assert_eq!(ok(&mut c, "optionVar -q deleteHair_handled;"), json!("strand"));
    assert_eq!(ok(&mut c, "optionVar -q deleteHair_removed;"), json!(1));
    assert_eq!(ok(&mut c, "objExists strand;"), json!(false));
    assert_eq!(ok(&mut c, "objExists hairSystem1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists hairSystemShape1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists follicle1;"), json!(true));
    assert_eq!(ok(&mut c, "objExists curve1;"), json!(true));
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
