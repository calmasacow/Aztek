//! The #1898 multi-procedure batch: fog, fillet curve, FLT light, follicle, IK system, NURBS
//! tessellation, particle collision, 3D texture placement, ramp and paint ramp pages, blend shape
//! soloing, image formats, Send To menus, XGen cut menu, suite settings and vertex count helpers.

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
fn take() -> Value {
    Value::Array(aztek_host::script_objects::take_template())
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1898.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("AEenvFogTemplate", &["AEenvFogTemplate", "checkFogType", "checkPhysicalFog", "checkUseHeight", "checkUseLayer", "checkWhichClipPlanes"]),
    ("AEfilletCurveTemplate", &["AEcircularNew", "AEcircularReplace", "AEfilletCurveTemplate", "AEfreeformBlendNew", "AEfreeformBlendReplace", "blendOptionControls"]),
    ("AEfltLightPointShapeTemplate", &["AEfltLightPointShapeTemplate", "checkFLTDecayRateBox", "checkFLTDirectionalType", "checkFLTDisplayMode", "checkFLTFadingMode", "checkFLTFogPunchMode"]),
    ("AEfollicleTemplate", &["AEfolliceUpdateSampling", "AEfollicleTemplate", "AEfollicleUpdateClumpWidth", "AEfollicleUpdateOverrideDynamics", "AEfollicleUpdateSimulationMethod", "AEfollicleUpdateStartAttract"]),
    ("AEikSystemTemplate", &["AEikSystemTemplate", "buildSolverPriorityList", "ikListSolverTypes", "replaceSolverPriorityList", "selectSolverItem", "unselectSolverItem"]),
    ("AEnurbsTessellateTemplate", &["AEnurbsAdvancedTessControls", "AEnurbsCheckTessSmoothEdge", "AEnurbsFormatControls", "AEnurbsTessellateTemplate", "AEnurbsUseChordHeightControls", "AEnurbsUseChordHeightRatioControls"]),
    ("AEparticleCollisionNew", &["AEparticleCollisionNew", "AEparticleCollisionReplace", "dynOffsetChange", "dynSetFriction", "dynSetOffset", "dynSetResilience"]),
    ("AEplace3dTextureTemplate", &["AEmakePlacementActive", "AEplace3dTextureTemplate", "PSfitPlacementToGroup", "PSinvokePlacement", "PSmakePlacement", "PSreplacePlacement"]),
    ("AErampTemplate", &["AEmakeRampInteractiveNew", "AEmakeRampInteractiveReplace", "AErampTemplate", "editRampNode", "editRampNodeAttributeDeleted", "editRampNodeSetVertical"]),
    ("artisanRampCallback", &["artisanCreateRamp", "artisanRampCallback", "artisanSetColorRampKey", "artisanUpdateRampColorEnable", "setRampMaxColorCallback", "setRampMinColorCallback"]),
    ("blendShapeToggleSoloState", &["blendShapeToggleSoloState", "getBlendShapeGroupChildItems", "getBlendShapeParentItems", "getOtherVisibleAttrs", "getTargetGroupChildItems", "getTargetParentItems"]),
    ("buildImageFormatsMenu", &["buildImageFormatsMenu", "imageFormatIsIMFPlugin", "imageFormatsMenuImfAttrId", "imageFormatsMenuImfExt", "imageFormatsMenuImfKey", "imageFormatsMenuSelectImfKey"]),
    ("buildSendToSubMenus", &["buildSendToAppMenu", "buildSendToSubMenus", "getSendToCommandForApp", "setSendToStatusDisplayCallback", "updateSendToAppMenu", "updateSendToStatusDisplay"]),
    ("contextXGenCutToolMM", &["contextXGenCutToolMM", "xgmSwitchCutMode", "xgmToggleCutFilterBackfaces", "xgmToggleCutInvertFrozenEffect", "xgmToggleCutPreselectionHighlight", "xgmToggleCutShowFrozen"]),
    ("createSuitesInteractionModeDialog", &["createSuitesInteractionModeDialog", "getSuitesInteractionModeSettings", "initializeSuitesInteractionModeSettings", "restoreSuitesInteractionModeSettings", "updateSuitesInteractionModeSettings", "updateSuitesSelectInteractionModeOptions"]),
    ("gameVertexCountUtils", &["gameVertexCount_evalOptPrefix", "gameVertexCount_evalOptPrefixActive", "gameVertexCount_evalOptPrefixesAll", "gameVertexCount_evalOptScript", "gameVertexCount_evalOptScriptActive", "gameVertexCount_evalOptScriptsAll"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 96, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(num(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(num(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
    assert_eq!(FILES.len(), 16);
}

#[test]
fn fog_page_dims_the_rows_it_should() {
    let mut c = Core::new();
    ok(&mut c, "source AEenvFogTemplate; window fogWin; columnLayout fogCol;");
    ok(&mut c, "createNode transform -n fogNode; addAttr -longName useLayer -attributeType bool fogNode; addAttr -longName physicalFog -attributeType bool fogNode; addAttr -longName useHeight -attributeType bool fogNode; addAttr -longName fogType -attributeType long fogNode; addAttr -longName distanceClipPlanes -attributeType long fogNode;");
    ok(&mut c, "setAttr fogNode.useLayer 1; setAttr fogNode.physicalFog 0;");
    ok(&mut c, "checkUseLayer(\"fogNode\"); checkUseHeight(\"fogNode\"); checkWhichClipPlanes(\"fogNode\"); checkFogType(\"fogNode\"); checkPhysicalFog(\"fogNode\");");
    assert!(!take().as_array().unwrap().is_empty());
    ok(&mut c, "AEenvFogTemplate(\"fogNode\");");
    assert!(!take().as_array().unwrap().is_empty());
}

#[test]
fn fillet_curve_switches_between_circular_and_freeform() {
    let mut c = Core::new();
    ok(&mut c, "source AEfilletCurveTemplate; window filWin; columnLayout filCol;");
    ok(&mut c, "createNode transform -n filNode; addAttr -longName circular -attributeType long filNode; addAttr -longName freeformBlend -attributeType long filNode; addAttr -longName blendControl -attributeType long filNode;");
    ok(&mut c, "setAttr filNode.circular 1; setAttr filNode.freeformBlend 1;");
    ok(&mut c, "AEcircularNew(\"filNode.circular\"); AEfreeformBlendNew(\"filNode.freeformBlend\"); blendOptionControls(\"filNode\");");
    assert!(ok(&mut c, "radioButtonGrp -exists filletCurveTypeBtn;").as_bool().unwrap_or(false));
}

#[test]
fn flt_light_and_follicle_callbacks_run() {
    let mut c = Core::new();
    ok(&mut c, "source AEfltLightPointShapeTemplate; source AEfollicleTemplate;");
    ok(&mut c, "createNode transform -n fltNode; addAttr -longName DirectionalType -attributeType long fltNode; addAttr -longName DecayRateBox -attributeType long fltNode; addAttr -longName FadingMode -attributeType bool fltNode; addAttr -longName FogPunchMode -attributeType bool fltNode; addAttr -longName DisplayMode -attributeType long fltNode; addAttr -longName DirectionalFalloffExponent -attributeType double fltNode;");
    ok(&mut c, "setAttr fltNode.DirectionalType 1; setAttr fltNode.DecayRateBox 2;");
    ok(&mut c, "checkFLTDirectionalType(\"fltNode\"); checkFLTDecayRateBox(\"fltNode\"); checkFLTFadingMode(\"fltNode\"); checkFLTFogPunchMode(\"fltNode\"); checkFLTDisplayMode(\"fltNode\");");
    ok(&mut c, "createNode transform -n folNode; addAttr -longName simulationMethod -attributeType long folNode; addAttr -longName overrideDynamics -attributeType bool folNode; addAttr -longName fixedSegmentLength -attributeType bool folNode; addAttr -longName startCurveAttract -attributeType double folNode; addAttr -longName clumpWidth -attributeType double folNode;");
    ok(&mut c, "setAttr folNode.simulationMethod 2; setAttr folNode.overrideDynamics 1;");
    ok(&mut c, "AEfollicleUpdateSimulationMethod(\"folNode\"); AEfollicleUpdateOverrideDynamics(\"folNode\"); AEfolliceUpdateSampling(\"folNode\"); AEfollicleUpdateStartAttract(\"folNode\"); AEfollicleUpdateClumpWidth(\"folNode\");");
}

#[test]
fn nurb_tessellation_controls_follow_the_format() {
    let mut c = Core::new();
    ok(&mut c, "source AEnurbsTessellateTemplate; window tessWin; columnLayout tessCol;");
    ok(&mut c, "createNode transform -n tessNode; addAttr -longName format -attributeType long tessNode; addAttr -longName explicitTessellationAttributes -attributeType bool tessNode; addAttr -longName useChordHeight -attributeType bool tessNode; addAttr -longName useChordHeightRatio -attributeType bool tessNode; addAttr -longName smoothEdge -attributeType bool tessNode;");
    ok(&mut c, "setAttr tessNode.format 2; setAttr tessNode.explicitTessellationAttributes 1;");
    ok(&mut c, "AEnurbsFormatControls(\"tessNode\"); AEnurbsUseChordHeightControls(\"tessNode\"); AEnurbsUseChordHeightRatioControls(\"tessNode\"); AEnurbsCheckTessSmoothEdge(\"tessNode\");");
    ok(&mut c, "AEnurbsAdvancedTessControls(\"tessNode\"); AEnurbsTessellateTemplate(\"tessNode\");");
    assert!(!take().as_array().unwrap().is_empty());
}

#[test]
fn particle_collision_setters_write_the_arrays() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleCollisionNew;");
    ok(&mut c, "createNode transform -n collNode; addAttr -longName collisionResilience -attributeType double -multi collNode; addAttr -longName collisionFriction -attributeType double -multi collNode; addAttr -longName collisionOffset -attributeType double -multi collNode;");
    ok(&mut c, "dynSetResilience(0.4, \"collNode\", 0); dynSetFriction(0.2, \"collNode\", 0); dynSetOffset(0.05, \"collNode\", 0);");
    assert!((ok(&mut c, "getAttr collNode.collisionResilience[0];").as_f64().unwrap() - 0.4).abs() < 1e-6);
    assert!((ok(&mut c, "getAttr collNode.collisionFriction[0];").as_f64().unwrap() - 0.2).abs() < 1e-6);
    assert!((ok(&mut c, "getAttr collNode.collisionOffset[0];").as_f64().unwrap() - 0.05).abs() < 1e-6);
    assert!(c.mel_checked("dynOffsetChange(\"collNode.collisionOffset[0]\", \"offset0\");").is_ok());
    ok(&mut c, "setAttr collNode.collisionOffset[0] 0;");
    assert!(c.mel_checked("dynOffsetChange(\"collNode.collisionOffset[0]\", \"offset0\");").is_err());
}

#[test]
fn placement_and_ramp_pages_build_their_buttons() {
    let mut c = Core::new();
    ok(&mut c, "source AEplace3dTextureTemplate; source AErampTemplate;");
    ok(&mut c, "window placeWin; columnLayout placeCol; polyCube -n placeNode;");
    ok(&mut c, "PSmakePlacement(\"placeNode.place3dTexture\");");
    assert_eq!(ok(&mut c, "button -exists placButton;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "button -exists fitButton;").as_bool(), Some(true));
    ok(&mut c, "AEmakePlacementActive(\"placeNode\");");
    ok(&mut c, "AEmakeRampInteractiveNew(\"placeNode.colorEntryList[0].colorEntry\", \"a\", \"b\", \"c\", \"d\");");
    ok(&mut c, "editRampNodeSetVertical(\"\", \"rampNodeAttributeEditor\", 1);");
    assert_eq!(num(&mut c, "optionVar -q editRampIsVertical;"), 1);
}

#[test]
fn artisan_ramp_uses_its_check_box() {
    let mut c = Core::new();
    ok(&mut c, "source artisanRampCallback; window artWin; columnLayout artCol;");
    ok(&mut c, "artisanCreateRamp(\"artCol\", 0);");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists artisanRampUseRamp;").as_bool(), Some(true));
    ok(&mut c, "checkBoxGrp -e -value1 0 artisanRampUseRamp; artisanUpdateRampColorEnable();");
    ok(&mut c, "setRampMinColorCallback(\"artAttrCtx\"); setRampMaxColorCallback(\"artAttrCtx\"); artisanSetColorRampKey(\"artAttrCtx\", \"artCol\"); artisanRampCallback(\"artAttrCtx\");");
}

#[test]
fn blend_shape_solo_helpers_answer_for_a_plain_node() {
    let mut c = Core::new();
    ok(&mut c, "source blendShapeToggleSoloState;");
    ok(&mut c, "createNode transform -n bsdNode; addAttr -longName targetVisibility -attributeType bool -multi bsdNode; setAttr bsdNode.targetVisibility[0] 1;");
    assert_eq!(ok(&mut c, "size(getOtherVisibleAttrs(\"bsdNode\", \"0\", \"\", 0));").as_i64(), Some(1));
    assert_eq!(ok(&mut c, "size(getTargetParentItems(\"bsdNode\", \"0\"));").as_i64().unwrap_or(0) >= 0, true);
    ok(&mut c, "blendShapeToggleSoloState(\"bsdNode\", \"0\", \"\");");
}

#[test]
fn image_formats_menu_lists_and_reads_back_a_key() {
    let mut c = Core::new();
    ok(&mut c, "source buildImageFormatsMenu; window imgWin; columnLayout imgCol; optionMenuGrp imgMenu;");
    ok(&mut c, "buildImageFormatsMenu(0, 0, 0, 0, 0);");
    let items = ok(&mut c, "optionMenuGrp -q -itemListShort imgMenu;").as_array().unwrap().len();
    assert!(items > 5);
    assert_eq!(num(&mut c, "imageFormatIsIMFPlugin(999);"), 0);
    assert_eq!(num(&mut c, "imageFormatIsIMFPlugin(1000);"), 1);
}

#[test]
fn send_to_commands_are_named_for_each_app() {
    let mut c = Core::new();
    ok(&mut c, "source buildSendToSubMenus;");
    assert_eq!(text(&mut c, "getSendToCommandForApp(\"Send\", \"Mudbox\");"), "SendAsNewSceneMudbox");
    assert_eq!(text(&mut c, "getSendToCommandForApp(\"Update\", \"3ds Max\");"), "UpdateCurrentScene3dsMax");
    assert_eq!(text(&mut c, "getSendToCommandForApp(\"Select\", \"Flame\");"), "SelectPreviousObjectsFlame");
    assert_eq!(text(&mut c, "getSendToCommandForApp(\"Add\", \"Nope\");"), "");
    ok(&mut c, "window sendWin; menu sendMenu; menuItem -subMenu true sendItem; menuItem -e -subMenu false sendItem;");
    ok(&mut c, "buildSendToSubMenus();");
}

#[test]
fn xgen_cut_menu_toggles_build() {
    let mut c = Core::new();
    ok(&mut c, "source contextXGenCutToolMM; window xgWin; popupMenu xgPop;");
    ok(&mut c, "xgmSwitchCutMode(\"screen\"); xgmToggleCutFilterBackfaces(); xgmToggleCutInvertFrozenEffect(); xgmToggleCutPreselectionHighlight(); xgmToggleCutShowFrozen();");
    ok(&mut c, "setParent -menu xgPop; contextXGenCutToolMM();");
    assert!(ok(&mut c, "popupMenu -q -itemArray xgPop;").as_array().unwrap().len() > 0);
}

#[test]
fn suite_settings_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source createSuitesInteractionModeDialog;");
    ok(&mut c, "initializeSuitesInteractionModeSettings();");
    assert_eq!(text(&mut c, "getSuitesInteractionModeSettings();"), "undefined");
    ok(&mut c, "window suiteWin; columnLayout suiteCol;");
    ok(&mut c, "createSuitesInteractionModeDialog();");
    ok(&mut c, "restoreSuitesInteractionModeSettings(1); updateSuitesSelectInteractionModeOptions(); updateSuitesInteractionModeSettings();");
}

#[test]
fn vertex_count_helpers_are_empty_without_the_command() {
    let mut c = Core::new();
    ok(&mut c, "source gameVertexCountUtils; optionVar -iv gameVertexCountEvaluator 1;");
    assert_eq!(text(&mut c, "gameVertexCount_evalOptScriptActive();"), "");
    assert_eq!(text(&mut c, "gameVertexCount_evalOptPrefixActive();"), "");
    assert_eq!(ok(&mut c, "size(gameVertexCount_evalOptScriptsAll());").as_i64(), Some(0));
    assert_eq!(ok(&mut c, "size(gameVertexCount_evalOptPrefixesAll());").as_i64(), Some(0));
}
