//! The #1902 multi-procedure batch: stereo look-through, cone and dynamic attribute paint, the
//! soccer ball tool, the primitive drag tool, render layer and render node windows, the custom
//! paint tool, blend shape target helpers, attribute deletion, filter actions, menu search,
//! channel box menus, hardware fog, HyperShade bins and the default run-time command helpers.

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
        .filter(|l| l.contains("procs_issue_1902.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("buildStereoLookthruMenu", &["buildStereoLookthruMenu", "lookThroughNewStereoCamera", "stereoCameraLookThroughSelected", "stereoCameraSwitchToCamera", "switchToStereoPanel"]),
    ("conePaint", &["conePaint", "finishConePaint", "getConePaintValue", "initConePaint", "setConePaintValue"]),
    ("createPolySoccerBallValues", &["changeSoccerBallAxisSetting", "changeSoccerBallEdgeLengthCallBack", "changeSoccerBallRadiusCallBack", "changeSoccerBallUVSettings", "createPolySoccerBallValues"]),
    ("createPrimitiveTool", &["createPrimitiveContextDrag", "createPrimitiveContextPress", "createPrimitiveContextRelease", "createPrimitiveTool", "placeOnGround"]),
    ("createRenderLayerOptionsUI", &["createRenderLayerOptionsUI", "updateRenderLayerEnableUI", "updateRenderLayerLayoutUI", "updateRenderLayerOptionsUI", "updateRenderLayerPassEnableUI"]),
    ("createRenderNode", &["createRenderNode", "createRenderNodeCB", "createRenderNodeLoadPluginCallback", "createRenderNodeUnloadPluginCallback", "refreshCreateRenderNodeWindow"]),
    ("customtoolPaint", &["customtoolPaintDisplay", "customtoolPaintProperties", "customtoolPaintToolOff", "customtoolPaintToolOn", "customtoolPaintValues"]),
    ("defaultRunTimeCommands", &["getFocusedHypershade", "getHypershadeNodeEditor", "rtcCatIcon", "rtcCatName", "scriptedPanelRunTimeCmdBackfaceCulling"]),
    ("doBlendShapeAddTargetPostDeformer", &["AddTransformNameWindow", "doBlendShapeAddNormalTarget", "doBlendShapeAddTargetPostDeformer", "postDeformerModeCB", "transformNameButtonCB"]),
    ("dynDeleteAttrWin", &["deleteDDA", "dynDeleteAttrWin", "enableBtnsDDA", "okayDDA", "resetDDA"]),
    ("dynamicAttrbPaint", &["dynamicAttrbPaint", "finishDynamicAttrbPaint", "getDynamicAttrbPaintValue", "initDynamicAttrbPaint", "setDynamicAttrbPaintValue"]),
    ("filterActionWindow", &["filterActionMenuCB", "filterActionWindow", "objectListCommand", "refreshFilterList", "refreshObjectList"]),
    ("findMenuItem", &["findMenuItem", "getMenuSetPrefix", "oldMenuSearch", "searchAllMenus", "searchOneMenu"]),
    ("generateChannelMenu", &["buildChannelBoxOptionMenu", "enableDisableChannelMenu", "generateChannelMenu", "toggleChannelBoxGraphEdSync", "toggleChannelBoxTimelineSync"]),
    ("hwFogOptions", &["UnCollapseHwFogTab", "hwFogOptions", "hwFogOptionsCallback", "hwFogOptionsSetup", "hwFogUpdateLinearControls"]),
    ("hyperShadeMultiBinOperationMenu", &["createBinFromSelectedObject", "hyperShadeCreateEmptyNewBin", "hyperShadeMasterBinMultiBinOperationMenu", "hyperShadeMultiBinOperationMenu", "selectUnassignedNodes"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 80, "ledger rows");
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
fn primitive_placement_and_drag_tool() {
    let mut c = Core::new();
    ok(&mut c, "source createPrimitiveTool;");
    let p = ok(&mut c, "placeOnGround(<<0,0,0>>, \"y\", {0,0,0,2,4,6}, 0);");
    assert!(p.is_array());
    let q = ok(&mut c, "placeOnGround(<<0,0,0>>, \"y\", {0,0,0,2,4,6}, 1);");
    assert!(q.is_array());
    ok(&mut c, "createPrimitiveTool(\"polyCube\");");
    assert_eq!(ok(&mut c, "draggerContext -q -exists createPrimitiveContext;").as_bool(), Some(true));
}

#[test]
fn cone_paint_creates_and_reads_back_a_cone() {
    let mut c = Core::new();
    ok(&mut c, "source conePaint;");
    ok(&mut c, "polyPlane -n coneShape -w 1 -h 1 -sx 2 -sy 2; string $cs[] = `listRelatives -s coneShape`;");
    let args = text(&mut c, "initConePaint($cs[0]);");
    assert!(args.contains("-id 0"), "{args}");
    assert!((ok(&mut c, "getConePaintValue(0, 0);").as_f64().unwrap_or(0.0) - 0.0).abs() < 1e-6);
    ok(&mut c, "setConePaintValue(0, 0, 1.0, 0,0,0, 0,1,0, 0,0,0);");
    assert!(ok(&mut c, "getConePaintValue(0, 0);").as_f64().unwrap_or(0.0) > 0.0);
    ok(&mut c, "finishConePaint(0);");
}

#[test]
fn dynamic_attribute_paint_writes_its_double_array() {
    let mut c = Core::new();
    ok(&mut c, "source dynamicAttrbPaint;");
    ok(&mut c, "polyCube -n dynShape;");
    let args = text(&mut c, "initDynamicAttrbPaint(\"dynShape\");");
    assert!(args.contains("-id"), "{args}");
    ok(&mut c, "setDynamicAttrbPaintValue(0, 2, 0.75);");
    assert!((ok(&mut c, "getDynamicAttrbPaintValue(0, 2);").as_f64().unwrap() - 0.75).abs() < 1e-6);
    ok(&mut c, "finishDynamicAttrbPaint(0);");
}

#[test]
fn soccer_ball_radius_and_edge_length_stay_linked() {
    let mut c = Core::new();
    ok(&mut c, "source createPolySoccerBallValues;");
    ok(&mut c, "window soccerWin; columnLayout soccerCol; floatSliderGrp createPolySoccerBallRadiusSlider; floatSliderGrp createPolySoccerBallSideLengthSlider;");
    ok(&mut c, "changeSoccerBallRadiusCallBack(\"createPolySoccerBallCtx\", 2.0);");
    let side = ok(&mut c, "floatSliderGrp -q -value createPolySoccerBallSideLengthSlider;").as_f64().unwrap();
    assert!(side > 0.0);
    ok(&mut c, "changeSoccerBallEdgeLengthCallBack(\"createPolySoccerBallCtx\", 3.0);");
    let radius = ok(&mut c, "floatSliderGrp -q -value createPolySoccerBallRadiusSlider;").as_f64().unwrap();
    assert!(radius > 0.0);
}

#[test]
fn render_layer_and_render_node_windows_build() {
    let mut c = Core::new();
    ok(&mut c, "source createRenderLayerOptionsUI; source createRenderNode;");
    ok(&mut c, "window rlWin; columnLayout rlCol;");
    ok(&mut c, "createRenderLayerOptionsUI(\"rlCol\", \"testRenderer\");");
    assert_eq!(ok(&mut c, "columnLayout -exists testRendererRenderLayerLayout;").as_bool(), Some(true));
    ok(&mut c, "updateRenderLayerOptionsUI(\"testRenderer\"); updateRenderLayerEnableUI(\"testRenderer\"); updateRenderLayerPassEnableUI(\"testRenderer\");");
    ok(&mut c, "createRenderNode(\"-textures\", \"\", \"\");");
    assert_eq!(ok(&mut c, "window -exists createRenderNodeWindow;").as_bool(), Some(true));
    assert!(c.mel_checked("createRenderNode(\"-nonsense\", \"\", \"\");").is_err());
}

#[test]
fn custom_paint_tool_adds_its_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source customtoolPaint;");
    ok(&mut c, "polyCube -n paintShape; string $ps[] = `listRelatives -s paintShape`; select -r $ps[0];");
    ok(&mut c, "customtoolPaintToolOn();");
    assert_eq!(ok(&mut c, "attributeQuery -node $ps[0] -exists customtoolWeights1;").as_bool(), Some(true));
    ok(&mut c, "customtoolPaintToolOff(); window cpWin; columnLayout cpCol; toolPropertyWindow -e -location (\"cpWin|cpCol\"); customtoolPaintProperties(); customtoolPaintValues(\"customtoolPaint\");");
    let ctx = text(&mut c, "customtoolPaintDisplay();");
    assert!(ctx.contains("customtoolPaint"));
}

#[test]
fn blend_shape_target_helpers_reject_bad_selections() {
    let mut c = Core::new();
    ok(&mut c, "source doBlendShapeAddTargetPostDeformer;");
    assert!(c.mel_checked("doBlendShapeAddTargetPostDeformer(\"\", 0, 0, \"\");").is_err());
    assert!(c.mel_checked("doBlendShapeAddNormalTarget(\"noSuchBlendShape\");").is_err());
    ok(&mut c, "polyCube -n bsBase; blendShape -n testBlendShape bsBase; select -r bsBase;");
    ok(&mut c, "doBlendShapeAddNormalTarget(\"testBlendShape\");");
    ok(&mut c, "postDeformerModeCB(); transformNameButtonCB(\"bsEditorTransformNameFBGrp\");");
    ok(&mut c, "AddTransformNameWindow(\"testBlendShape\");");
    assert_eq!(ok(&mut c, "window -exists transformWindow;").as_bool(), Some(true));
}

#[test]
fn delete_attribute_window_lists_user_attributes() {
    let mut c = Core::new();
    ok(&mut c, "source dynDeleteAttrWin;");
    ok(&mut c, "polyCube -n ddaShape; addAttr -longName myExtra -attributeType long ddaShape;");
    assert_eq!(num(&mut c, "dynDeleteAttrWin({\"ddaShape\"});"), 1);
    assert_eq!(ok(&mut c, "window -exists DeleteAttrWin;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "textScrollList -q -numberOfItems attrLst;").as_i64().unwrap_or(0) > 0, true);
    ok(&mut c, "enableBtnsDDA(); resetDDA(); deleteDDA();");
}

#[test]
fn filter_action_window_lists_and_refreshes() {
    let mut c = Core::new();
    ok(&mut c, "source filterActionWindow;");
    ok(&mut c, "filterActionWindow();");
    assert_eq!(ok(&mut c, "window -exists filterActionWindow;").as_bool(), Some(true));
    ok(&mut c, "refreshFilterList(); refreshObjectList(); objectListCommand(); filterActionMenuCB(\"apply\");");
}

#[test]
fn menu_search_and_channel_menu_answer() {
    let mut c = Core::new();
    ok(&mut c, "source findMenuItem; source generateChannelMenu;");
    ok(&mut c, "window findWin; menu findMenu; menuItem -label \"Open Scene\"; scrollField searchResultsTextField; checkBox searchCaseSensitive;");
    ok(&mut c, "searchAllMenus(\"Open\");");
    assert_eq!(text(&mut c, "getMenuSetPrefix(\"findMenu\");"), "");
    ok(&mut c, "window cbWin; popupMenu cbMenu; generateChannelMenu(\"cbMenu\", 1);");
    assert!(ok(&mut c, "popupMenu -q -itemArray cbMenu;").as_array().unwrap().len() > 3);
    ok(&mut c, "toggleChannelBoxGraphEdSync(1); toggleChannelBoxGraphEdSync(0); toggleChannelBoxTimelineSync(1); toggleChannelBoxTimelineSync(0);");
    ok(&mut c, "optionMenuGrp cbOptions; setParent -menu cbOptions; buildChannelBoxOptionMenu(\"cbOptions\");");
    assert!(ok(&mut c, "optionMenuGrp -q -itemListShort cbOptions;").as_array().unwrap().len() > 3);
}

#[test]
fn hardware_fog_keeps_its_values_and_builds_its_box() {
    let mut c = Core::new();
    ok(&mut c, "source hwFogOptions;");
    ok(&mut c, "hwFogOptionsSetup(\"\", 1);");
    assert_eq!(text(&mut c, "optionVar -q hwFogMode;"), "linear");
    let cmd = text(&mut c, "hwFogOptions(2, \"modelPanel1\");");
    assert!(cmd.starts_with("modelEditor -e"), "{cmd}");
    ok(&mut c, "hwFogOptions(1, \"modelPanel1\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists hwFogMode;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "floatSliderGrp -exists hwFogDense;").as_bool(), Some(true));
    ok(&mut c, "optionMenuGrp -e -select 2 hwFogMode; hwFogUpdateLinearControls(0);");
}

#[test]
fn hyper_shade_bin_menu_builds_its_entries() {
    let mut c = Core::new();
    ok(&mut c, "source hyperShadeMultiBinOperationMenu;");
    ok(&mut c, "window hsWin; columnLayout hsCol; popupMenu hsMenu;");
    ok(&mut c, "hyperShadeMasterBinMultiBinOperationMenu(\"hsMenu\", \"hsCol\");");
    assert_eq!(ok(&mut c, "popupMenu -q -itemArray hsMenu;").as_array().unwrap().len(), 3);
    ok(&mut c, "hyperShadeMultiBinOperationMenu(\"hsCol\", \"hsCol\");");
    assert_eq!(ok(&mut c, "iconTextButton -exists createBinBarButton;").as_bool(), Some(true));
    ok(&mut c, "polyCube -n binShape; select -r binShape; selectUnassignedNodes(\"hsCol\");");
}

#[test]
fn stereo_and_runtime_command_helpers_are_quiet_without_plugins() {
    let mut c = Core::new();
    ok(&mut c, "source buildStereoLookthruMenu; source defaultRunTimeCommands;");
    ok(&mut c, "window stWin; popupMenu stMenu;");
    ok(&mut c, "buildStereoLookthruMenu(\"stMenu\", \"StereoPanel\");");
    ok(&mut c, "lookThroughNewStereoCamera(\"stereo\", \"StereoPanel\"); stereoCameraSwitchToCamera(\"camera1\", \"StereoPanel\"); switchToStereoPanel(\"StereoPanel\");");
    assert_eq!(text(&mut c, "getFocusedHypershade();"), "");
    assert_eq!(text(&mut c, "getHypershadeNodeEditor();"), "");
    ok(&mut c, "rtcCatName(\"Test.Cat\", \"Test Category\"); rtcCatIcon(\"Test.Cat\", \"icon.png\");");
    ok(&mut c, "window runWin; scriptedPanelRunTimeCmdBackfaceCulling(\"modelPanel1\");");
}
