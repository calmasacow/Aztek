//! drInit: the transform context state, selection modes, marking menus, cut/bridge prompts and the Modeling Toolkit panel.

use std::sync::{Mutex, MutexGuard};

use aztek_host::Core;
use serde_json::json;

/// The selection masks belong to the application, not to one scene, and the batch script drives them too: the tests
/// here take turns so one cannot change the masks another is reading.
static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

#[test]
fn utilities_context_and_transform_state() {
    let _turn = turn();
    let mut c = Core::new();
    ok(&mut c, "source drInit;");
    assert_eq!(ok(&mut c, "gbl_float_round(1.2345, 2);"), json!(1.23));
    assert_eq!(ok(&mut c, "modelingToolkit_melToUI(0.5, \"Percent\");"), json!("50%"));
    assert_eq!(ok(&mut c, "modelingToolkit_uiToMel(\"50%\", \"Percent\", \"percent\");"), json!("0.5"));
    assert_eq!(ok(&mut c, "dR_xpmToPng(\"a.xpm\");"), json!("a.png"));

    ok(&mut c, "polyCube -n box; select -r box; setToolTo Move;");
    assert_eq!(int(&mut c, "dR_isMoveCtx();"), 1);
    assert_eq!(int(&mut c, "dR_isTransformCtx();"), 1);
    assert_eq!(int(&mut c, "dR_isRotateCtx();"), 0);
    ok(&mut c, "setToolTo Rotate;");
    assert_eq!(int(&mut c, "dR_isRotateCtx();"), 1);
    ok(&mut c, "setToolTo Scale;");
    assert_eq!(int(&mut c, "dR_isScaleCtx();"), 1);
    ok(&mut c, "setToolTo Move;");
    assert_eq!(text(&mut c, "dR_getParent(\"boxShape\");").ends_with("box"), true);
    assert_eq!(int(&mut c, "dR_isCtrlHeld();"), 0);
    assert_eq!(int(&mut c, "dR_isShiftHeld();"), 0);
    ok(&mut c, "dR_execObjStrings({\"box\"}, \"select\", \"\");");
    assert_eq!(ok(&mut c, "dR_getTransformMode();"), json!("Move"));
    assert_eq!(ok(&mut c, "dR_getTransformOptionsLabel();"), json!("Move Tool"));
    ok(&mut c, "dR_init; dR_createHUDElements; dR_updateHUD; dR_refreshHUD; dR_updateCounter;");

    let values = ok(&mut c, "dR_getTransformValues();");
    assert_eq!(values.as_array().unwrap().len(), 9);
    ok(&mut c, "dR_setTransformValue 0 5; dR_transformFloat \"y\" 2;");
    assert_eq!(ok(&mut c, "getAttr box.tx;"), json!(5.0));
    assert_eq!(ok(&mut c, "getAttr box.ty;"), json!(2.0));

    ok(&mut c, "window -title \"DR\" drWin; columnLayout drCol; textField dRNumericalInput; textField -e -text \"3\" dRNumericalInput; dR_numericalInputChangeCommand \"x\";");
    assert_eq!(ok(&mut c, "getAttr box.tx;"), json!(3.0));

    ok(&mut c, "dR_setTransformStepSnapMode 1; dR_setTransformStepSnapStep 0.5;");
    assert_eq!(int(&mut c, "dR_transformStepSnapMode();"), 1);
    assert_eq!(ok(&mut c, "dR_transformStepSnapStep();"), json!(0.5));
    ok(&mut c, "dR_toggleTransformStepSnapMode;");
    assert_eq!(int(&mut c, "dR_transformStepSnapMode();"), 0);
    ok(&mut c, "dR_manipSizeOptionCB; dR_matchManipSize; dR_snapOptionCB;");
    ok(&mut c, "dR_enterForSnap; dR_exitForSnap; dR_enableTweakMarquee; dR_disableTweakMarquee; dR_releaseAllStickies;");
    ok(&mut c, "dR_brushResizeKeysCB; dR_toolEditKeysCB; dR_manipEntered; dR_adjustPivotPress; dR_adjustPivotRelease; dR_adjustPivotToggle; dR_isEditingPivot;");
    ok(&mut c, "dR_setActiveHandle 1; dR_setActiveHandleRunCmd 2; dR_setActiveAxis 0; dR_setActiveTransformAxis 1; dR_isAxisActive 1; dR_isTransformAxisActive 0; dR_getActiveHandle; dR_getAxisStates 1; dR_getHandleFromAxisStates {0,1,0} \"Move\" 1;");
}

#[test]
fn selection_menus_prompts_and_panels() {
    let _turn = turn();
    let mut c = Core::new();
    ok(&mut c, "source drInit;");
    ok(&mut c, "polyPlane -n plane -sx 1 -sy 1; select -r plane.map[0] plane.map[1];");
    assert_eq!(int(&mut c, "dR_haveSelectedComponents();"), 1);
    ok(&mut c, "dR_setSelType \"uv\";");
    assert_eq!(ok(&mut c, "dR_getComponentSelType();"), json!("uv"));
    assert_eq!(ok(&mut c, "dR_getSelType();"), json!("uv"));
    ok(&mut c, "dR_getSelCurve();");
    ok(&mut c, "dR_convertSelection \"vertex\"; dR_setSelType \"vertex\"; dR_selTypeChanged \"facet\"; dR_toggleSelectionMode \"edge\" 0 1;");
    ok(&mut c, "dR_setSelConst \"shell\"; dR_setSelConstAngle 45; dR_toggleSelConst; dR_updateSelConstAngle; dR_updateSelConstField;");
    ok(&mut c, "dR_setCameraBasedSelection \"camera\"; dR_toggleCameraBasedSelection; dR_updateCameraBasedSelectionField; dR_getCameraBasedSelection;");
    ok(&mut c, "dR_selPrefChanged; dR_selTransformKeysCB; dR_setExtend 1; dR_updateExtendField;");
    ok(&mut c, "dR_setSymmetryMode \"object\"; dR_toggleSym; dR_doToggleSymmetry; dR_shouldAllowSymmetry; dR_validSymmetrySelection; dR_validateSymMesh; dR_setSymMesh; dR_getSymmetryLabel; dR_getSymmetryMode; dR_symmetryEnabled;");
    ok(&mut c, "dR_performSymmetrize; dR_performSymmetryFlip;");
    ok(&mut c, "dR_toggleSlide; dR_setSlideType \"surface\"; dR_updateSlideField; dR_setRelaxAffects 1; dR_updateRelaxAffectsField; dR_setModelEditorTypes; dR_tglSafeFrame;");
    ok(&mut c, "dR_contextPanel; dR_ctxHelp; dR_isPanelVisible; dR_isTexturePanelVisible;");
    ok(&mut c, "dR_ToggleCommandPanel; dR_updateCommandPanel; dR_isPanelVisible; dR_exitNex;");

    ok(&mut c, "popupMenu drMenu1; dR_buildTransformModeMenu \"drMenu1\"; dR_toggleTransformModeMenu \"drMenu1\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems drMenu1;"), 4);
    ok(&mut c, "popupMenu drMenu2; dR_buildTransformMM \"\"; dR_buildExtendMenu \"drMenu2\"; dR_buildManipCoordSpaceMenu \"drMenu2\"; dR_buildSelConstMenu \"drMenu2\"; dR_buildSlideMenu \"drMenu2\"; dR_buildStepSnapMenu \"drMenu2\"; dR_buildSymMenu \"drMenu2\"; dR_buildCameraBasedSelectionMenu \"drMenu2\"; dR_buildRelaxAffectsMenu \"drMenu2\";");
    ok(&mut c, "popupMenu drRight; dR_buildRightMM \"drRight\"; popupMenu drMain; DRBuildMenus; popupMenu drCustom; drBuildCustomMenus; DRRebuildHotboxMenus; DRUseModelingToolkitMM \"drMain\";");
    ok(&mut c, "dR_TranslateToolMarkingMenuPopDown; dR_RotateToolMarkingMenuPopDown; dR_ScaleToolMarkingMenuPopDown; dR_SelectToolMarkingMenuPopDown;");
    ok(&mut c, "dR_addModeBtn \"mode\"; dR_addRepeatManip \"Move\"; dR_repeatManip \"Move\";");

    ok(&mut c, "polyCube -n cutbox; select -r cutbox.e[0]; dr_polyCut 0; dR_doMeshConnect; dR_performBridge; nPolyBridgeFaces; nPerformPolyBridgeEdge; dR_noMeshDeformerWarning;");
    ok(&mut c, "dR_bevelPrompt \"bevel1\" \"a,b\"; dR_extrudePrompt \"extrude1\" \"a\"; dR_vertExtrudePrompt \"extrude2\" \"b\";");
    assert!(text(&mut c, "optionVar -q dRBevelPrompt;").contains("bevel1"));
    ok(&mut c, "dR_multiCutManipBaseAndSmooth; dR_multiCutManipForceBaseAndSmoothToggle 1; dR_setSliceMode \"quad\" 1; dR_resetCutColorSliders;");
    ok(&mut c, "window -title \"DR\" drWin; columnLayout drCol; colorSliderGrp drColor; dR_adjustColorSliderOpt \"drColor\" \"dRCutColor\"; dR_reloadTexture \"tex.png\";");
    ok(&mut c, "dR_conformToLiveSurface; dR_liveSurfaceActive; dR_setQuadDrawMeshAlpha; dR_setQuadDrawMeshColorOverride; dR_setQuadDrawSnapToBackfaces; dR_updateToolSettings;");

    ok(&mut c, "popupMenu drDock; nexBuildDockMenu \"drDock\"; dRSaveShelves; dRRestoreShelves; dRShelfSizeChanged \"shelf1\"; dRSetSoftSelFalloffType 2;");
    ok(&mut c, "window -title \"MT\" mtWin; columnLayout mtCol; button mtBtn; MTcbButtonOn \"mtCol\" \"mtBtn\"; MTcbButtonOff \"mtCol\" \"mtBtn\"; mtkBtnCmd \"polyCube\"; mtkBtnCmd2 \"polySphere\" \"\";");
    ok(&mut c, "nexBuildLiveSurfaceFrame \"mtCol\" \"1\"; nexBuildPanel \"mtCol\"; showModelingToolkit; reloadNex; reloadNexPanel; dR_createNEXDockControl; dR_exitNex;");
    assert_eq!(ok(&mut c, "window -exists modelingToolkitWindow;"), json!(true));
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "drInit.mel" && f[4] == "done").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let _turn = turn();
    let mut c = Core::new();
    ok(&mut c, "source drInit;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_host_limited_forms_are_callable() {
    let _turn = turn();
    let mut c = Core::new();
    ok(&mut c, "source drInit;");
    assert_eq!(ok(&mut c, "dR_getTransformValues();"), json!([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));
    assert_eq!(ok(&mut c, "dR_getSelCurve();"), json!(""));
    assert_eq!(ok(&mut c, "dR_performSymmetrize();"), json!(null));
    assert_eq!(ok(&mut c, "dR_performSymmetryFlip();"), json!(null));
    assert_eq!(ok(&mut c, "dRSaveShelves(); dRRestoreShelves(); dRShelfSizeChanged \"shelf1\";"), json!(null));
    assert_eq!(ok(&mut c, "dR_xpmToPng(\"/tmp/dR.xpm\");"), json!("/tmp/dR.png"));
}

#[test]
fn batch_check() {
    let _turn = turn();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/dr_init.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
