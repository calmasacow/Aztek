//! Batch 8 of the single-procedure `others` scripts: each script defines its one procedure and the procedure runs with
//! a scene and window that give it something to work on.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

struct Case {
    file: &'static str,
    setup: &'static str,
    call: &'static str,
}

const CASES: &[Case] = &[
    Case { file: "PolygonsBuildToolsMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "PolygonsBuildToolsMenu(\"batchMenu\")" },
    Case { file: "PolygonsNormalsMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "PolygonsNormalsMenu(\"batchMenu\")" },
    Case { file: "PolygonsSelectMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "PolygonsSelectMenu(\"batchMenu\")" },
    Case { file: "PolygonsSubdivideMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "PolygonsSubdivideMenu(\"batchMenu\")" },
    Case { file: "RenLightingSelectLights.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "RenLightingSelectLights()" },
    Case { file: "RenLightingSelectObjects.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "RenLightingSelectObjects()" },
    Case { file: "RenStereoMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "RenStereoMenu(\"batchMenu\")" },
    Case { file: "RenTexturingMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "RenTexturingMenu(\"batchMenu\")" },
    Case { file: "ShiftClickSmartDupe.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "ShiftClickSmartDupe(1)" },
    Case { file: "SymmetrizeUVBrushOptionsPopup.mel", setup: "", call: "SymmetrizeUVBrushOptionsPopup()" },
    Case { file: "SymmetrizeUVBrushValues_ResetTool.mel", setup: "", call: "SymmetrizeUVBrushValues_ResetTool(\"symCtx\")" },
    Case { file: "TODO.mel", setup: "", call: "TODO(\"note\",\"test\",\"X-1\")" },
    Case { file: "Unfold3DBrushValues_ResetTool.mel", setup: "", call: "Unfold3DBrushValues_ResetTool(\"unfoldCtx\")" },
    Case { file: "Unfold3DFixNonManifold.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "Unfold3DFixNonManifold({\"nonManifoldEdge\"})" },
    Case { file: "activatePanZoom.mel", setup: "", call: "activatePanZoom()" },
    Case { file: "addAEFilter.mel", setup: "", call: "addAEFilter(\"testType\")" },
    Case { file: "addAEFilters.mel", setup: "polyCube -n testCube1;", call: "addAEFilters({\"testCube1\"})" },
    Case { file: "addActiveToNSystem.mel", setup: "createNode nCloth -n testCloth1; createNode nucleus -n testNucleus1;", call: "addActiveToNSystem(\"testCloth1\",\"testNucleus1\")" },
    Case { file: "addAttributeEditorNodeHelp.mel", setup: "", call: "addAttributeEditorNodeHelp(\"testType\",\"testHelp\")" },
    Case { file: "addBinsToHyperShadeBinList.mel", setup: "", call: "addBinsToHyperShadeBinList({\"testBin1\"})" },
    Case { file: "addCameraToStereoCameraSet.mel", setup: "", call: "addCameraToStereoCameraSet(\"testRig\",\"testPanel\")" },
    Case { file: "addCurvesToHairSystem.mel", setup: "", call: "addCurvesToHairSystem()" },
    Case { file: "addNewShelfTab.mel", setup: "", call: "addNewShelfTab(\"testShelf\")" },
    Case { file: "addPanelCategory.mel", setup: "", call: "addPanelCategory(\"testCategory\",\"\",\"testCommand\")" },
    Case { file: "addPassiveToNSystem.mel", setup: "createNode nRigid -n testRigid1; createNode nucleus -n testNucleus1;", call: "addPassiveToNSystem(\"testRigid1\",\"testNucleus1\")" },
    Case { file: "addRelatedAEFilter.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "addRelatedAEFilter()" },
    Case { file: "addSelectTypeItem.mel", setup: "", call: "addSelectTypeItem(\"Marker\",\"testType\",\"Test Type\")" },
    Case { file: "addSelectedAEFilter.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "addSelectedAEFilter()" },
    Case { file: "addSelectedToEditorWithOptions.mel", setup: "window batchWin; columnLayout batchCol; outlinerEditor testEditor;", call: "addSelectedToEditorWithOptions(\"\",\"testEditor\")" },
    Case { file: "addSharedOutlinerEditor.mel", setup: "window batchWin; columnLayout batchCol; outlinerEditor testOutliner;", call: "addSharedOutlinerEditor(\"batchCol\",\"testOutliner\")" },
    Case { file: "addTextureToShaderLayered.mel", setup: "shadingNode -asShader lambert -n testShader1; shadingNode -asTexture file -n testTex1;", call: "addTextureToShaderLayered(\"testShader1\",\"testTex1\",0,0,0)" },
    Case { file: "addToLayeredTx.mel", setup: "shadingNode -asTexture file -n testTex1;", call: "addToLayeredTx(\"\",\"testTex1\",0,0,0)" },
    Case { file: "addTwoCurves.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -n testCurve1; curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -n testCurve2; select -r testCurve1 testCurve2;", call: "addTwoCurves()" },
    Case { file: "alternativeLoft.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -n testCurve1; curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -n testCurve2; select -r testCurve1 testCurve2;", call: "alternativeLoft()" },
    Case { file: "animImportExportInitStrings.mel", setup: "", call: "animImportExportInitStrings()" },
    Case { file: "animSweep.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -n testCurve1; select -r testCurve1;", call: "animSweep(1,10,1,1,0,3,1,0,0)" },
    Case { file: "animationEditorFileCallback.mel", setup: "", call: "animationEditorFileCallback()" },
    Case { file: "appendToCmdPlaceHoldersForSelectionItems.mel", setup: "", call: "string $c = appendToCmdPlaceHoldersForSelectionItems(\"test\",2)" },
    Case { file: "applyCaddyAttribPreset.mel", setup: "polyCube -n testCube1;", call: "applyCaddyAttribPreset(\"testCube1\")" },
    Case { file: "applyHypergraphSettings.mel", setup: "", call: "applyHypergraphSettings(\"testPanel\")" },
    Case { file: "applyOnCameras.mel", setup: "", call: "applyOnCameras(\"nearClipPlane\", 0.2)" },
    Case { file: "arcProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "arcProperties(\"arcPage\",\"threePointArcCtx\")" },
    Case { file: "arcValues.mel", setup: "window batchWin; columnLayout batchCol;", call: "arcValues(\"threePointArcCtx\",\"threePointArc\",\"threePointArcCtx\")" },
    Case { file: "art3dPaintAssignFileTextures.mel", setup: "polyCube -n testCube1; select -r testCube1; shadingNode -asShader lambert -n testShader1; sets -renderable true -noSurfaceShader true -name testSG1 -empty; defaultNavigation -force true -connectToExisting -source testShader1 -destination testSG1; sets -edit -forceElement testSG1 testCube1;", call: "art3dPaintAssignFileTextures(\"color\")" },
    Case { file: "art3dPaintCheckDefaultBrush.mel", setup: "", call: "art3dPaintCheckDefaultBrush(\"Paint\")" },
    Case { file: "art3dPaintGetPaintableAttr.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "string $c = art3dPaintGetPaintableAttr()" },
    Case { file: "art3dPaintHardwareSetup.mel", setup: "polyCube -n testCube1; select -r testCube1; shadingNode -asShader lambert -n testShader1; sets -renderable true -noSurfaceShader true -name testSG1 -empty; defaultNavigation -force true -connectToExisting -source testShader1 -destination testSG1; sets -edit -forceElement testSG1 testCube1;", call: "art3dPaintHardwareSetup()" },
    Case { file: "art3dPaintOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "art3dPaintOptionsPopup()" },
    Case { file: "art3dPaintRestoreBrushSettings.mel", setup: "", call: "art3dPaintRestoreBrushSettings(\"Paint\")" },
    Case { file: "art3dPaintSetPaintAttr.mel", setup: "", call: "art3dPaintSetPaintAttr()" },
    Case { file: "art3dPaintStoreBrushSettings.mel", setup: "", call: "art3dPaintStoreBrushSettings()" },
    Case { file: "art3dPaintUpdateTextures.mel", setup: "shadingNode -asTexture file -n testTex1;", call: "art3dPaintUpdateTextures(\"none.png\")" },
    Case { file: "artAttrBlendShapeProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "artAttrBlendShapeProperties()" },
    Case { file: "artAttrBlendShapeTargetMenu.mel", setup: "window batchWin; columnLayout batchCol; textScrollList blendShapeTargetList; polySphere -n bsBase1; polySphere -n bsTarget1; select -r bsBase1 bsTarget1; blendShape; select -r bsTarget1;", call: "artAttrBlendShapeTargetMenu(\"batchCol\",\"artAttrCtx\")" },
    Case { file: "artAttrCacheCallback.mel", setup: "", call: "artAttrCacheCallback(\"artAttrCtx\")" },
    Case { file: "artAttrCacheProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "artAttrCacheProperties()" },
    Case { file: "artAttrCacheToolScript.mel", setup: "", call: "artAttrCacheToolScript(4)" },
    Case { file: "artAttrColorPerVertexToolScript.mel", setup: "", call: "artAttrColorPerVertexToolScript(4)" },
    Case { file: "artAttrCreateMenuItems.mel", setup: "window batchWin; columnLayout batchCol; popupMenu -parent batchCol batchPopup;", call: "artAttrCreateMenuItems(\"batchPopup\",\"mesh|testCube1|color\",{})" },
    Case { file: "artAttrNClothCallback.mel", setup: "", call: "artAttrNClothCallback(\"artAttrCtx\")" },
    Case { file: "artAttrNClothToolScript.mel", setup: "", call: "artAttrNClothToolScript(4,\"thicknessPerVertex\")" },
    Case { file: "artAttrNComponentCallback.mel", setup: "", call: "artAttrNComponentCallback(\"artAttrCtx\")" },
    Case { file: "artAttrNComponentToolScript.mel", setup: "", call: "artAttrNComponentToolScript(4,\"strengthPerVertex\")" },
    Case { file: "artAttrOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artAttrOptionsPopup()" },
    Case { file: "artAttrPaintInstSelectAllDN.mel", setup: "", call: "artAttrPaintInstSelectAllDN(\"cluster\",\"weights\")" },
    Case { file: "artAttrPaintMenu.mel", setup: "window batchWin; columnLayout batchCol; popupMenu -parent batchCol batchPopup;", call: "artAttrPaintMenu(\"batchPopup\")" },
    Case { file: "artAttrSkinSetInfluenceAsCurrent.mel", setup: "", call: "artAttrSkinSetInfluenceAsCurrent(\"testInfluence\")" },
    Case { file: "artBaseOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artBaseOptionsPopup()" },
    Case { file: "artPaintVertexInitPaintableAttr.mel", setup: "", call: "artPaintVertexInitPaintableAttr()" },
    Case { file: "artPuttyOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artPuttyOptionsPopup()" },
    Case { file: "artSelectOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artSelectOptionsPopup()" },
    Case { file: "artSelectProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "artSelectProperties()" },
    Case { file: "artSelectValues.mel", setup: "window batchWin; columnLayout batchCol; columnLayout artSelect;", call: "artSelectValues(\"artSelectCtx\")" },
    Case { file: "artSetPaintOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artSetPaintOptionsPopup()" },
    Case { file: "artSetPaintProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "artSetPaintProperties()" },
    Case { file: "artSetPaintSelectSet.mel", setup: "window batchWin; columnLayout batchCol; textScrollList artSetPaintScrollList; textFieldGrp objectSetNameField;", call: "artSetPaintSelectSet(\"testSet\")" },
    Case { file: "artUserPaintInitPaintableAttr.mel", setup: "", call: "artUserPaintInitPaintableAttr()" },
    Case { file: "artUserPaintOptionsPopup.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu; setParent -menu batchMenu;", call: "artUserPaintOptionsPopup()" },
    Case { file: "artisanUtilities.mel", setup: "", call: "string $c = getNodeNameFromAbsolutePath(\"|a|b\")" },
    Case { file: "askUserIfLayerModeChangeIsOK.mel", setup: "createNode animLayer -n testLayer1;", call: "askUserIfLayerModeChangeIsOK(\"testLayer1\",1)" },
    Case { file: "assignHairConstraint.mel", setup: "", call: "assignHairConstraint(0)" },
    Case { file: "assignHairSystem.mel", setup: "", call: "assignHairSystem(\"\")" },
    Case { file: "assignNSolver.mel", setup: "createNode nCloth -n testCloth1; createNode nucleus -n testNucleus1; select -r testCloth1;", call: "assignNSolver(\"testNucleus1\")" },
    Case { file: "assignShadingGroups.mel", setup: "polyCube -n testCube1; select -r testCube1; sets -renderable true -empty -name testSG1;", call: "assignShadingGroups({\"testCube1\"},\"testSG1\")" },
    Case { file: "assumeRetargetRestPose.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "assumeRetargetRestPose()" },
    Case { file: "atomLayerCommands.mel", setup: "createNode animLayer -n testLayer1;", call: "string $c[] = atomGetAllLayersOrdered()" },
    Case { file: "attachBlendCurve.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -p 3 0 0 -n testCurve1; select -r testCurve1;", call: "string $c = attachBlendCurve()" },
    Case { file: "attachBlendSurface.mel", setup: "nurbsPlane -n testSurf1; select -r testSurf1.u[0];", call: "string $c = attachBlendSurface()" },
    Case { file: "attachCurveLine.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -p 3 0 0 -n testCurve1; curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -p 3 1 0 -n testCurve2; select -r testCurve1 testCurve2;", call: "string $c = attachCurveLine(0)" },
    Case { file: "attachCurveMidPoint.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -p 3 0 0 -n testCurve1; curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -p 3 1 0 -n testCurve2; select -r testCurve1 testCurve2;", call: "string $c[] = attachCurveMidPoint(0)" },
    Case { file: "attachCurveTangent.mel", setup: "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -p 3 0 0 -n testCurve1; curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -p 3 1 0 -n testCurve2; select -r testCurve1 testCurve2;", call: "string $c = attachCurveTangent(0)" },
    Case { file: "attachCurvesToHairSystem.mel", setup: "createNode hairSystem -n testHair1; curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -n testCurve1;", call: "attachCurvesToHairSystem(\"testHair1\",{\"testCurve1\"},0)" },
    Case { file: "attachFolliclesToHairSystem.mel", setup: "createNode hairSystem -n testHair1; createNode follicle -n testFollicle1;", call: "attachFolliclesToHairSystem(\"testHair1\",{\"testFollicle1\"})" },
    Case { file: "attachNObjectToHair.mel", setup: "createNode hairSystem -n testHair1; polyCube -n testMesh1;", call: "attachNObjectToHair(\"testHair1\",\"testMeshShape1\",0)" },
    Case { file: "attachWithoutMoving.mel", setup: "nurbsPlane -n testSurf1; nurbsPlane -n testSurf2; select -r testSurf1.u[0] testSurf2.u[0];", call: "attachWithoutMoving()" },
    Case { file: "autoCreateCharacter.mel", setup: "polyCube -n testCube1; createNode animCurveTL -n testAnim1; connectAttr -force testAnim1.output testCube1.translateX; select -r testCube1;", call: "string $c = autoCreateCharacter(\"1\",{})" },
    Case { file: "bakeCustomOrient.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "bakeCustomOrient(10,20,30)" },
    Case { file: "batchRenderOptions.mel", setup: "", call: "batchRenderOptions()" },
    Case { file: "bestPlaneTexturingProperties.mel", setup: "window batchWin; columnLayout batchCol;", call: "bestPlaneTexturingProperties()" },
    Case { file: "bestPlaneTexturingValues.mel", setup: "window batchWin; columnLayout batchCol;", call: "bestPlaneTexturingValues(\"testCtx\")" },
];

fn ledger_names() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    let files: Vec<&str> = CASES.iter().map(|c| c.file).collect();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && files.contains(&f[3])).then(|| (f[0].to_string(), f[3].to_string()))
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    for case in CASES {
        ok(&mut c, &format!("source {};", case.file.trim_end_matches(".mel")));
    }
    let names = ledger_names();
    assert!(names.len() >= CASES.len(), "a ledger procedure for every script");
    for (name, file) in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{file}: {name}");
    }
}

#[test]
fn the_option_and_command_helpers_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source addAEFilter; source addPanelCategory; source appendToCmdPlaceHoldersForSelectionItems; source artisanUtilities; source SymmetrizeUVBrushValues_ResetTool;");
    ok(&mut c, "addAEFilter(\"testType\");");
    assert_eq!(ok(&mut c, "optionVar -query activeAEShowFilterTypes;"), json!(["testType"]));
    assert_eq!(ok(&mut c, "optionVar -query activeAEShowFilterStates;"), json!([1]));
    assert_eq!(ok(&mut c, "addPanelCategory(\"catA\", \"\", \"fillA\");"), json!(1));
    assert_eq!(ok(&mut c, "appendToCmdPlaceHoldersForSelectionItems(\"doIt\", 2);"), json!("doIt %0 %1 ;"));
    assert_eq!(ok(&mut c, "getNodeNameFromAbsolutePath(\"|grp|node1\");"), json!("node1"));
    ok(&mut c, "SymmetrizeUVBrushValues_ResetTool(\"symCtx\");");
    assert_eq!(ok(&mut c, "optionVar -query polySymmetrizeUVAxisOffset;"), json!(0.5));
    assert_eq!(ok(&mut c, "optionVar -query polySymmetrizeUVFloodShells;"), json!(0));
}

#[test]
fn the_scene_helpers_change_the_scene() {
    let mut c = Core::new();
    ok(&mut c, "source bakeCustomOrient; source askUserIfLayerModeChangeIsOK; source ShiftClickSmartDupe; source atomLayerCommands;");
    ok(&mut c, "polyCube -n testCube1; select -r testCube1;");
    assert_eq!(ok(&mut c, "bakeCustomOrient(10, 20, 30);"), json!(1));
    assert_eq!(ok(&mut c, "getAttr testCube1.rotateX;"), json!(10.0));
    ok(&mut c, "createNode animLayer -n testLayer1;");
    assert_eq!(ok(&mut c, "askUserIfLayerModeChangeIsOK(\"testLayer1\", 1);"), json!(1));
    ok(&mut c, "polyCube -n testCube2; select -r testCube2;");
    ok(&mut c, "ShiftClickSmartDupe(1);");
    assert_eq!(ok(&mut c, "size(`ls -selection`);"), json!(1));
    let layers = ok(&mut c, "atomGetAllLayersOrdered();");
    assert!(layers.as_array().is_some_and(|a| !a.is_empty()));
}

#[test]
fn the_batch_script_runs() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/others_batch08.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_runs() {
    for case in CASES {
        let mut c = Core::new();
        ok(&mut c, &format!("source {};", case.file.trim_end_matches(".mel")));
        ok(&mut c, "if (`window -exists batchWin`) deleteUI -window batchWin;");
        if !case.setup.is_empty() {
            ok(&mut c, case.setup);
        }
        c.mel_checked(case.call)
            .unwrap_or_else(|e| panic!("{}: {}: {e}", case.file, case.call));
    }
}
