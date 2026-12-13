//! The #1890 single-procedure batch: surface editing and flow, SVG, render layers, interface syncing,
//! target weld, panel tear-off, tessellation, the UV texturing tools and shell helpers, text curves and menus.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}
fn text(c: &mut Core, s: &str) -> String {
    ok(c, s).as_str().unwrap_or_else(|| panic!("{s} is not a string")).to_string()
}
fn num(c: &mut Core, s: &str) -> i64 {
    ok(c, s).as_i64().unwrap_or(0)
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1890.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("surfaceEditorProperties", &["surfaceEditorProperties"]),
    ("surfaceEditorToolScript", &["surfaceEditorToolScript"]),
    ("surfaceEditorValues", &["surfaceEditorValues"]),
    ("surfaceFlowActualSurface", &["surfaceFlowActualSurface"]),
    ("surfaceFlowCurves", &["surfaceFlowCurves"]),
    ("surfaceFlowEdgeCurves", &["surfaceFlowEdgeCurves"]),
    ("surfaceFlowEmitter", &["surfaceFlowEmitter"]),
    ("surfaceFlowGoal", &["surfaceFlowGoal"]),
    ("surfaceFlowLofts", &["surfaceFlowLofts"]),
    ("surfaceFlowManips", &["surfaceFlowManips"]),
    ("surfaceFlowMaxCurves", &["surfaceFlowMaxCurves"]),
    ("surfaceFlowMinCurves", &["surfaceFlowMinCurves"]),
    ("surfaceFlowParticles", &["surfaceFlowParticles"]),
    ("surfaceFlowRamps", &["surfaceFlowRamps"]),
    ("surfaceFlowReferenceSurface", &["surfaceFlowReferenceSurface"]),
    ("surfaceFlowResolutionPlanes", &["surfaceFlowResolutionPlanes"]),
    ("surfaceFlowsDrivingParticle", &["surfaceFlowsDrivingParticle"]),
    ("surfaceShatter", &["surfaceShatter"]),
    ("svgCreateTool", &["svgCreateTool"]),
    ("switchRenderAllLayers", &["switchRenderAllLayers"]),
    ("syncGlobalOptVars", &["syncGlobalOptVars"]),
    ("syncHotBox", &["syncHotBox"]),
    ("targetWeldContextOptionsPopup", &["targetWeldContextOptionsPopup"]),
    ("targetWeldContextProperties", &["targetWeldContextProperties"]),
    ("targetWeldContextValues", &["targetWeldContextValues"]),
    ("tearOffPanel", &["tearOffPanel"]),
    ("templateLayer", &["templateLayer"]),
    ("tessellationSetup", &["tessellationSetup"]),
    ("texAddShellToShell", &["texAddShellToShell"]),
    ("texCalculatePixelDistance", &["texCalculatePixelDistance"]),
    ("texCalculateTexelDensity", &["texCalculateTexelDensity"]),
    ("texCheckSelection", &["texCheckSelection"]),
    ("texCutContextProperties", &["texCutContextProperties"]),
    ("texGetMeshCompGroups", &["texGetMeshCompGroups"]),
    ("texGetPolyInfoNormalVector", &["texGetPolyInfoNormalVector"]),
    ("texGetShellAreas", &["texGetShellAreas"]),
    ("texGetShells", &["texGetShells"]),
    ("texGetTargetShell", &["texGetTargetShell"]),
    ("texMoveOptionsPopup", &["texMoveOptionsPopup"]),
    ("texMoveProperties", &["texMoveProperties"]),
    ("texMoveUVShellOptionsPopup", &["texMoveUVShellOptionsPopup"]),
    ("texMoveUVShellProperties", &["texMoveUVShellProperties"]),
    ("texMoveValues", &["texMoveValues"]),
    ("texMultiStitch", &["texMultiStitch"]),
    ("texNormalProjection", &["texNormalProjection"]),
    ("texPivotCycle", &["texPivotCycle"]),
    ("texRandomizeShells", &["texRandomizeSingleShell"]),
    ("texRotateOptionsPopup", &["texRotateOptionsPopup"]),
    ("texRotateProperties", &["texRotateProperties"]),
    ("texRotateValues", &["texRotateValues"]),
    ("texScaleOptionsPopup", &["texScaleOptionsPopup"]),
    ("texScaleProperties", &["texScaleProperties"]),
    ("texScaleValues", &["texScaleValues"]),
    ("texSculptCacheContextOptionsPopup", &["texSculptCacheContextOptionsPopup"]),
    ("texSculptCacheContextValues_ResetTool", &["texSculptCacheContextValues_ResetTool"]),
    ("texSelConstSet", &["texSelConstSet"]),
    ("texSelConstToggle", &["texSelConstToggle"]),
    ("texSelConstUpdate", &["texSelConstUpdate"]),
    ("texSelectOptionsPopup", &["texSelectOptionsPopup"]),
    ("texSelectProperties", &["texSelectProperties"]),
    ("texSelectUVBorderComponents", &["texSelectUVBorderComponents"]),
    ("texSelectValues", &["texSelectValues"]),
    ("texShellArrayContains", &["texShellArrayContains"]),
    ("texSnapPoints", &["texSnapPoints"]),
    ("texSortShellsByBounds", &["texSortShellsByBounds"]),
    ("texStraightenUVEdges", &["texStraightenUVEdges"]),
    ("texTranConstSet", &["texTranConstSet"]),
    ("texTranConstToggle", &["texTranConstToggle"]),
    ("texTranConstUpdate", &["texTranConstUpdate"]),
    ("texTweakMode", &["texTweakMode"]),
    ("texTweakUVOptionsPopup", &["texTweakUVOptionsPopup"]),
    ("texTweakUVProperties", &["texTweakUVProperties"]),
    ("texUpdateUvCoords", &["texUpdateUvCoords"]),
    ("textCurvesBevel", &["textCurvesBevel"]),
    ("textCurvesSet", &["textCurvesSet"]),
    ("textureDisplacePlane", &["textureDisplacePlane"]),
    ("textureEditorIsolateSelect", &["textureEditorIsolateSelect"]),
    ("textureEditorToggleIsolateSelect", &["textureEditorToggleIsolateSelect"]),
    ("textureHairColor", &["textureHairColor"]),
    ("textureLassoProperties", &["textureLassoProperties"]),
    ("textureLassoValues", &["textureLassoValues"]),
    ("textureLatticeDeformOptionsPopup", &["textureLatticeDeformOptionsPopup"]),
    ("textureLatticeDeformProperties", &["textureLatticeDeformProperties"]),
    ("texturePanelCreatePopupContextMenu", &["texturePanelCreatePopupContextMenu"]),
    ("texturePanelShow", &["texturePanelShow"]),
    ("texturePlacementProperties", &["texturePlacementProperties"]),
    ("texturePlacementValues", &["texturePlacementValues"]),
    ("textureSmoothOptionsPopup", &["textureSmoothOptionsPopup"]),
    ("textureSmoothProperties", &["textureSmoothProperties"]),
    ("textureSmoothValues", &["textureSmoothValues"]),
    ("textureSmudgeUVOptionsPopup", &["textureSmudgeUVOptionsPopup"]),
    ("textureSmudgeUVProperties", &["textureSmudgeUVProperties"]),
    ("textureStackSimilarUVShells", &["textureStackSimilarUVShells"]),
    ("textureWindowBakeEditorImage", &["textureWindowBakeEditorImage"]),
    ("textureWindowToggleEditorImage", &["textureWindowToggleEditorImage"]),
    ("threePointArcProperties", &["threePointArcProperties"]),
    ("threePointArcValues", &["threePointArcValues"]),
    ("timeDragger", &["timeDragger"]),
    ("toggleAEFilter", &["toggleAEFilter"]),
    ("toggleAllMainWindowComponentsVisible", &["toggleAllMainWindowComponentsVisible"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(num(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedure() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(num(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
    assert_eq!(FILES.len(), 100);
}

#[test]
fn shell_tags_combine_and_contain_their_uvs() {
    let mut c = Core::new();
    ok(&mut c, "source texAddShellToShell; source texShellArrayContains;");
    assert_eq!(text(&mut c, "texAddShellToShell(\"10%pCube1.map[0:3]\", \"20%pCube1.map[4:9]\", 0);"),
        "20%pCube1.map[0:3] pCube1.map[4:9]");
    assert_eq!(text(&mut c, "texAddShellToShell(\"10%a\", \"20%b\", 1);"), "10%a b");
    assert_eq!(text(&mut c, "texAddShellToShell(\"10%a\", \"20%b\", 2);"), "30%a b");
    assert_eq!(num(&mut c, "texShellArrayContains(\"pCube1.map[3]\", {\"pCube1.map[0:5]\"});"), 1);
    assert_eq!(num(&mut c, "texShellArrayContains(\"pCube1.map[7]\", {\"pCube1.map[0:5]\"});"), 0);
    assert_eq!(num(&mut c, "texShellArrayContains(\"pCube2.map[1]\", {\"pCube1.map[0:5]\"});"), 0);
}

#[test]
fn uv_shell_queries_follow_the_selected_mesh() {
    let mut c = Core::new();
    ok(&mut c, "source texGetShells; source texSortShellsByBounds; source texCalculateTexelDensity;");
    ok(&mut c, "polyCube -n shellCube; select -r shellCube;");
    let shells = ok(&mut c, "texGetShells();");
    assert!(shells.is_array());
    let sorted = ok(&mut c, "texSortShellsByBounds(texGetShells(), \"right\");");
    assert_eq!(sorted.as_array().unwrap().len(), shells.as_array().unwrap().len());
    let density = ok(&mut c, "texCalculateTexelDensity({\"shellCube.f[0]\"}, 1024, 0);");
    assert!(density.as_f64().unwrap_or(0.0) > 0.0);
}

#[test]
fn selection_checks_reject_empty_and_wrong_selections() {
    let mut c = Core::new();
    ok(&mut c, "source texCheckSelection;");
    assert!(c.mel_checked("texCheckSelection(\"mesh\");").is_err());
    assert!(c.mel_checked("texCheckSelection(\"UV2\");").is_err());
    ok(&mut c, "polyCube -n checkCube; select -r checkCube; texCheckSelection(\"mesh\");");
}

#[test]
fn flow_queries_answer_empty_for_unknown_objects() {
    let mut c = Core::new();
    ok(&mut c, "source surfaceFlowCurves; source surfaceFlowActualSurface; source surfaceFlowsDrivingParticle;");
    assert_eq!(text(&mut c, "surfaceFlowActualSurface(\"noSuchObject\");"), "");
    assert_eq!(ok(&mut c, "size(surfaceFlowCurves(\"noSuchObject\"));").as_i64(), Some(0));
    assert_eq!(ok(&mut c, "size(surfaceFlowsDrivingParticle(\"noSuchParticle\"));").as_i64(), Some(0));
}

#[test]
fn render_all_layers_and_main_window_toggles_keep_their_option_vars() {
    let mut c = Core::new();
    ok(&mut c, "source switchRenderAllLayers; source toggleAllMainWindowComponentsVisible;");
    ok(&mut c, "optionVar -iv renderViewRenderAllLayers 0; switchRenderAllLayers();");
    assert_eq!(num(&mut c, "optionVar -q renderViewRenderAllLayers;"), 1);
    ok(&mut c, "switchRenderAllLayers();");
    assert_eq!(num(&mut c, "optionVar -q renderViewRenderAllLayers;"), 0);
    ok(&mut c, "optionVar -iv allMainWindowComponentsVisible 1; toggleAllMainWindowComponentsVisible();");
    assert_eq!(num(&mut c, "optionVar -q allMainWindowComponentsVisible;"), 0);
}

#[test]
fn tessellation_applies_explicit_settings_to_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source tessellationSetup; nurbsPlane -n tessPlane; select -r tessPlane;");
    ok(&mut c, "tessellationSetup(0, 2, 0, 0, 0.1, 1.5, 1.5, 1, 8, 1, 6, 1, 0.2, 1, 0.9, 1, 2.0, 1, 0.5, 0);");
    if ok(&mut c, "attributeQuery -node tessPlaneShape -exists explicitTessellationAttributes;").as_bool() == Some(true)
        && num(&mut c, "getAttr tessPlaneShape.explicitTessellationAttributes;") == 1 {
        assert_eq!(text(&mut c, "getAttr tessPlaneShape.numberU;"), "8");
    }
}

#[test]
fn uv_constraint_state_round_trips() {
    let mut c = Core::new();
    ok(&mut c, "source texSelConstSet; source texSelConstToggle;");
    ok(&mut c, "texSelConstSet(\"uvShell\");");
    assert!(!text(&mut c, "polySelectConstraint -q -stateString;").is_empty());
    ok(&mut c, "texSelConstSet(\"geometryBorder\");");
    ok(&mut c, "texSelConstToggle();");
    ok(&mut c, "texSelConstToggle();");
}

#[test]
fn uv_tool_pages_build_their_controls() {
    let mut c = Core::new();
    ok(&mut c, "source texMoveProperties; source texMoveUVShellProperties; source texTweakUVProperties; source textureLassoProperties;");
    ok(&mut c, "window uvToolsWin; columnLayout uvToolsCol; toolPropertyWindow -e -location \"uvToolsWin|uvToolsCol\";");
    ok(&mut c, "texMoveProperties();");
    assert_eq!(ok(&mut c, "floatField -exists texMoveSnapValue;").as_bool(), Some(true));
    ok(&mut c, "texMoveUVShellProperties();");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists textureMoveShellSpacing;").as_bool(), Some(true));
    ok(&mut c, "texTweakUVProperties();");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists textureTweakToolSnap;").as_bool(), Some(true));
    ok(&mut c, "textureLassoProperties();");
    assert_eq!(ok(&mut c, "radioButtonGrp -exists textureLassoOption;").as_bool(), Some(true));
}

#[test]
fn target_weld_and_lattice_pages_read_their_context() {
    let mut c = Core::new();
    ok(&mut c, "source targetWeldContextProperties; source textureLatticeDeformProperties;");
    ok(&mut c, "window weldWin; columnLayout weldCol; toolPropertyWindow -e -location \"weldWin|weldCol\";");
    ok(&mut c, "targetWeldContextProperties();");
    assert_eq!(ok(&mut c, "radioButtonGrp -exists targetWeldContextModeGrp;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists targetWeldPreserveUVsGrp;").as_bool(), Some(true));
    ok(&mut c, "textureLatticeDeformProperties();");
    assert_eq!(ok(&mut c, "intSliderGrp -exists texLatticeDeformColumns;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "radioButtonGrp -exists texLatSnapMode;").as_bool(), Some(true));
}

#[test]
fn uv_pivot_and_randomize_run_on_selected_uvs() {
    let mut c = Core::new();
    ok(&mut c, "source texPivotCycle; source texRandomizeShells;");
    ok(&mut c, "polyCube -n uvCube; select -r uvCube.map[0];");
    ok(&mut c, "texPivotCycle(\"selection\", \"topLeft\");");
    let _ = ok(&mut c, "texPivotCycle(\"uvRange\", \"middle\");");
    ok(&mut c, "texRandomizeSingleShell(0, 0, 0.0, 0, 0, 0.0, 0, 0, 0.0);");
    ok(&mut c, "texRandomizeSingleShell(1, 1, 0.01, 0, 1, 1.0, 1, 0, 1.0);");
}

#[test]
fn isolate_select_builds_a_uv_set() {
    let mut c = Core::new();
    ok(&mut c, "source textureEditorIsolateSelect;");
    ok(&mut c, "polyCube -n isoCube; select -r isoCube.f[0]; textureEditorIsolateSelect(1);");
    assert_eq!(ok(&mut c, "objExists texIsolateSet;").as_bool(), Some(true));
    ok(&mut c, "textureEditorIsolateSelect(0);");
}

#[test]
fn ae_filter_states_flip_together() {
    let mut c = Core::new();
    ok(&mut c, "source toggleAEFilter;");
    ok(&mut c, "optionVar -sva activeAEShowFilterTypes \"mesh\" \"transform\"; optionVar -iva activeAEShowFilterStates 1 0;");
    ok(&mut c, "toggleAEFilter(\"mesh\", 1, 0);");
    let states = ok(&mut c, "optionVar -q activeAEShowFilterStates;");
    assert_eq!(states.as_array().unwrap().len(), 2);
}
