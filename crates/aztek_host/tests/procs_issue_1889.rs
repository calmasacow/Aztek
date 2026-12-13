//! Issue 1889: the S utility procedures — the project, ramp, render layer, rendering engine, rigid body, sculpt
//! target, hair, shelf and skin setters, the shading relationship sheets, the shelves, the show helpers, the
//! smoothing, snapping, soft modification, Birail, blend shape and spiral tools, and the stereo camera, stitch,
//! STL, IPR, preset, last action, Studio and sub-surface helpers.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1889.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(
            &mut c,
            &format!("source \"{}\";", f[3].trim_end_matches(".mel")),
        );
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_setters_change_the_scene_and_options() {
    let mut c = Core::new();
    ok(&mut c, "source \"setProjectFromFileDialog\"; source \"setRenderLayerSystemInModalPanel\"; source \"setRenderingEngineInModelPanel\"; source \"setRigidKeyframe\"; source \"setSculptTargetIndex\"; source \"setSelectedHairCurves\"; source \"setSmoothSkinInfluence\"; source \"setStampDensity\"; source \"setState\"; source \"setTRSResetPivotMode\"; source \"setTRSOrientJoint\";");
    ok(
        &mut c,
        "global string $gOperationMode = \"open\"; setProjectFromFileDialog();",
    );
    assert_eq!(
        text(&mut c, "global string $gOperationMode; $gOperationMode;"),
        "open"
    );
    ok(&mut c, "setRenderLayerSystemInModalPanel(0);");
    assert_eq!(int(&mut c, "optionVar -query renderSetupEnable;"), 0);
    ok(&mut c, "setRenderingEngineInModelPanel(\"ogs\");");
    assert_eq!(text(&mut c, "optionVar -query vp2RenderingEngine;"), "ogs");
    ok(
        &mut c,
        "polyCube -n rigidCube; select -r rigidCube; setRigidKeyframe(1);",
    );
    ok(
        &mut c,
        "polyCube -n sculptCube; setSculptTargetIndex(\"sculptCube\", 0, 0, 1.0);",
    );
    ok(&mut c, "setSelectedHairCurves(\"start\", \"rest\");");
    ok(&mut c, "setSmoothSkinInfluence(\"joint1\");");
    ok(&mut c, "setStampDensity(1.5);");
    ok(&mut c, "setState(\"expression\", 0); setState(\"all\", 1);");
    ok(&mut c, "setTRSResetPivotMode(1);");
    assert_eq!(int(&mut c, "optionVar -query trsManipsResetPivotMode;"), 1);
    ok(&mut c, "setTRSOrientJoint(\"\", {}, \"Move\");");
}

#[test]
fn the_visibility_and_shelf_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"setShelfStyle\"; source \"setShelfVisible\"; source \"setShelfStyle\"; source \"setStatusLineVisible\"; source \"setTimeSliderVisible\"; source \"setToolboxVisible\"; source \"shelfStyle\";");
    ok(&mut c, "window shelfWin1889; tabLayout shelfTabs1889;");
    ok(&mut c, "global string $gShelfTopLevel = \"shelfTabs1889\";");
    ok(&mut c, "setShelfStyle(\"iconOnly\", \"Small\"); shelfStyle(\"iconOnly\", \"Small\", \"noSuchShelf\");");
    ok(&mut c, "setShelfVisible(1); setShelfVisible(0); setStatusLineVisible(0); setTimeSliderVisible(0); setToolboxVisible(0);");
}

#[test]
fn the_shelves_fill_buttons() {
    let mut c = Core::new();
    let shelves = [
        "shelf_Animation",
        "shelf_Curves",
        "shelf_Dynamics",
        "shelf_FX",
        "shelf_FXCaching",
        "shelf_General",
        "shelf_Hair",
        "shelf_MotionGraphics",
        "shelf_NCloth",
        "shelf_Polygons",
        "shelf_Rigging",
        "shelf_Sculpting",
        "shelf_Shelf1",
        "shelf_Shelf2",
        "shelf_Surfaces",
        "shelf_UVEditing",
    ];
    for shelf in shelves {
        ok(&mut c, &format!("source \"{shelf}\";"));
    }
    ok(
        &mut c,
        "window shelvesWin1889; shelfLayout shelfLayout1889;",
    );
    for shelf in shelves {
        ok(&mut c, &format!("{shelf}();"));
    }
    assert!(
        int(
            &mut c,
            "shelfLayout -query -numberOfChildren shelfLayout1889;"
        ) > 0
    );
}

#[test]
fn the_shading_relationship_sheets_build() {
    let mut c = Core::new();
    ok(&mut c, "source \"shadingGeometryRelProperties\"; source \"shadingGeometryRelValues\"; source \"shadingLightRelProperties\"; source \"shadingLightRelValues\";");
    ok(
        &mut c,
        "window shadingWin1889; columnLayout shadingColumn1889;",
    );
    ok(&mut c, "shadingGeometryRelProperties();");
    assert!(flag(&mut c, "radioButtonGrp -exists shadingGeometryMode;"));
    ok(
        &mut c,
        "shadingGeometryRelValues(\"shadingGeometryRelCtx\");",
    );
    ok(&mut c, "shadingLightRelProperties();");
    assert!(flag(&mut c, "radioButtonGrp -exists shadingLightMode;"));
    ok(&mut c, "shadingLightRelValues(\"shadingLightRelCtx\");");
}

#[test]
fn the_shelf_button_menu_and_ramp_helper_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"shelfButtonPMO\"; source \"setRampAttributeFromOptionVar\";",
    );
    ok(&mut c, "window shelfButtonWin; menu shelfButtonMenu;");
    ok(
        &mut c,
        "shelfButtonPMO(\"shelfButtonMenu\", 0, \"someButton\", \"// magic\")",
    );
    assert_eq!(
        int(&mut c, "popupMenu -query -numberOfItems shelfButtonMenu;"),
        1
    );
    ok(&mut c, "shadingNode -asTexture ramp -name ramp1889; optionVar -stringArray rampTest1889 {\"1,0,1\",\"0,1,0\"};");
    ok(
        &mut c,
        "setRampAttributeFromOptionVar(\"ramp1889\", \"colorEntryList\", \"rampTest1889\");",
    );
}

#[test]
fn the_show_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"shouldAppearInNodeCreateUI\"; source \"shouldHiliteAfterCompute\"; source \"showBatchRender\"; source \"showDAGLevel\"; source \"showDGLevel\"; source \"showManip\"; source \"showManipOptionsPopup\"; source \"showManipProperties\"; source \"showManipValues\"; source \"showMinorNodes\"; source \"showPanelCameraEditor\";");
    assert_eq!(int(&mut c, "shouldAppearInNodeCreateUI(\"mesh\");"), 1);
    assert_eq!(
        int(&mut c, "shouldAppearInNodeCreateUI(\"materialFacade\");"),
        0
    );
    let _ = int(&mut c, "shouldHiliteAfterCompute();");
    ok(&mut c, "showBatchRender();");
    ok(
        &mut c,
        "showDAGLevel(\"hyperGraph1\"); showDGLevel(\"hyperGraph1\");",
    );
    ok(
        &mut c,
        "polyCube -n showCube1889; showManip(\"showCube1889\");",
    );
    ok(
        &mut c,
        "window showManipWin; columnLayout showManipCol; menu showManipMenu;",
    );
    ok(
        &mut c,
        "setParent -menu showManipMenu; showManipOptionsPopup();",
    );
    ok(
        &mut c,
        "showManipProperties(); showManipValues(\"showManipCtx\");",
    );
    assert!(flag(
        &mut c,
        "floatFieldGrp -exists showManipMoveSnapValue;"
    ));
    ok(&mut c, "showMinorNodes(1); showMinorNodes(0);");
    ok(&mut c, "showPanelCameraEditor(\"\");");
}

#[test]
fn the_obsolete_show_helpers_error() {
    let mut c = Core::new();
    ok(&mut c, "source \"showHelpURL\"; source \"showLayerEditor\"; source \"spBirailHistoryAttributes\"; source \"spBirailHistoryLink\"; source \"spBirailHistoryReset\"; source \"spBirailProperties\"; source \"spBirailValues\";");
    assert!(c
        .mel_checked("showHelpURL(\"http://example.com\");")
        .is_err());
    assert!(c.mel_checked("showLayerEditor(\"layers\");").is_err());
    assert!(c.mel_checked("spBirailProperties();").is_err());
    assert!(c.mel_checked("spBirailValues(\"ctx\");").is_err());
}

#[test]
fn the_smoothing_and_snapping_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"smoothParamSurface\"; source \"smoothSkinWeightValues\"; source \"smoothTangent\"; source \"smoothTangentToolScript\"; source \"smoothingDisplayToggle\"; source \"snapCvsToCvs\"; source \"snapTogetherToolProperties\"; source \"snapTogetherToolValues\"; source \"snappingEditorUpdate\"; source \"snappingEditorWin\";");
    ok(
        &mut c,
        "nurbsPlane -n smoothSurface1889; select -r smoothSurface1889; smoothParamSurface(0, 1);",
    );
    ok(
        &mut c,
        "polyCube -n smoothSkinCube1889; smoothSkinWeightValues(\"smoothSkinCube1889\");",
    );
    ok(&mut c, "smoothTangentToolScript(4);");
    ok(&mut c, "polyCube -n smoothProxyCube1889;");
    assert!(
        c.mel_checked("smoothingDisplayToggle(1);").is_err(),
        "a plain cube has no smoothing proxy"
    );
    ok(
        &mut c,
        "changeSmoothProxyDisplay(1, \"noSuchObject\", \"noSuchSmooth\");",
    );
    ok(&mut c, "nurbsPlane -n snapSurfaceA1889; nurbsPlane -n snapSurfaceB1889; select -r snapSurfaceA1889.cv[0][0] snapSurfaceB1889.cv[0][0];");
    assert_eq!(int(&mut c, "snapCvsToCvs();"), 0);
    ok(&mut c, "window snapTogetherWin; columnLayout snapTogetherCol; snapTogetherToolProperties(); snapTogetherToolValues(\"snapTogetherCtx\");");
    assert!(flag(
        &mut c,
        "checkBoxGrp -exists snapTogetherToolSnapPolygonFace;"
    ));
    ok(&mut c, "snappingEditorWin(); snappingEditorUpdate();");
    assert!(flag(&mut c, "window -exists snappingEditorWin;"));
}

#[test]
fn the_soft_modification_and_blend_shape_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"softModProperties\"; source \"specifyBlendShapeCallback\";",
    );
    ok(
        &mut c,
        "window softModWin1889; columnLayout softModCol1889; softModProperties();",
    );
    assert!(flag(
        &mut c,
        "floatSliderGrp -exists softModCtrlFloatRadius;"
    ));
    ok(&mut c, "window blendShapeWin1889; columnLayout blendShapeCol1889; optionMenuGrp -label \"Shapes\" bsList; textFieldGrp bsNode;");
    ok(
        &mut c,
        "specifyBlendShapeCallback(1); specifyBlendShapeCallback(0);",
    );
    assert!(!flag(&mut c, "optionMenuGrp -query -enable bsList;"));
}

#[test]
fn the_spiral_and_sub_surface_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"spiralSurface\"; source \"subSurface\";");
    let spiral = text(&mut c, "spiralSurface(4, 2, 2, 0.2);");
    assert!(!spiral.is_empty());
    ok(&mut c, "nurbsPlane -n subSurface1889; select -r subSurface1889.u[0] subSurface1889.u[1] subSurface1889.v[0] subSurface1889.v[1];");
    let piece = text(&mut c, "subSurface();");
    assert!(!piece.is_empty());
}

#[test]
fn the_stereo_and_stitch_helpers_guard_their_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source \"stereoCameraCBwrapper\"; source \"stereoCameraInitStrings\"; source \"stereoCameraMenuScript\"; source \"stereoCameraSimpleRig\"; source \"stitchAndExplodeShell\"; source \"stitchSrfHistoryAttributes\"; source \"stitchSrfHistoryLink\"; source \"stitchSrfHistoryReset\"; source \"stitchSrfProperties\"; source \"stitchSrfToolScript\"; source \"stitchSrfValues\";");
    ok(
        &mut c,
        "stereoCameraCBwrapper(\"stereoCamera\", \"nothing\");",
    );
    ok(
        &mut c,
        "stereoCameraInitStrings(); stereoCameraMenuScript(\"modelPanel1\");",
    );
    let rig = strs(&mut c, "stereoCameraSimpleRig();");
    assert_eq!(rig.len(), 3, "{rig:?}");
    ok(&mut c, "nurbsPlane -n stitchPlaneA1889; nurbsPlane -n stitchPlaneB1889; select -r stitchPlaneA1889 stitchPlaneB1889;");
    assert!(
        c.mel_checked("stitchAndExplodeShell();").is_err(),
        "the stitch shell nodes are not in this build"
    );
    ok(&mut c, "window stitchWin1889; columnLayout stitchCol1889;");
    ok(
        &mut c,
        "stitchSrfProperties(); stitchSrfValues(\"stitchSurfaceCtx\");",
    );
    assert!(flag(&mut c, "floatSliderGrp -exists weight1Slider;"));
    assert_eq!(text(&mut c, "stitchSrfToolScript(3);"), "stitchSrfContext");
    ok(&mut c, "stitchSrfHistoryAttributes(\"stitchCol1889\", \"noSuchNode\", \"none\"); stitchSrfHistoryLink(\"stitchCol1889\", \"noSuchNode\");");
    assert!(c
        .mel_checked("stitchSrfHistoryReset(\"a\", \"b\", \"c\");")
        .is_err());
}

#[test]
fn the_stl_and_studio_option_boxes_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"stlExportOptions\"; source \"stlImportOptions\"; source \"studioTransOptions\"; source \"stlImportInitStrings\";");
    ok(
        &mut c,
        "window optionsWin1889; scrollLayout optionsScroll1889;",
    );
    assert_eq!(int(&mut c, "stlExportOptions(\"optionsScroll1889\", \"post\", \"Binary=0;linearUnits=2\", \"saveEvalString\");"), 1);
    assert_eq!(
        int(
            &mut c,
            "stlExportOptions(\"optionsScroll1889\", \"query\", \"\", \"saveEvalString\");"
        ),
        1
    );
    assert!(text(
        &mut c,
        "global string $gSavedEvalString; $gSavedEvalString;"
    )
    .contains("linearUnits=2"));
    assert_eq!(int(&mut c, "stlImportOptions(\"optionsScroll1889\", \"post\", \"mergeVertices=1;vertexTolerance=0.01;linearUnits=1\", \"saveEvalString\");"), 1);
    assert_eq!(
        int(
            &mut c,
            "stlImportOptions(\"optionsScroll1889\", \"query\", \"\", \"saveEvalString\");"
        ),
        1
    );
    assert!(text(
        &mut c,
        "global string $gSavedEvalString; $gSavedEvalString;"
    )
    .contains("mergeVertices=1"));
    assert_eq!(int(&mut c, "studioTransOptions(\"optionsScroll1889\", \"post\", \"Axis=1;Raytrace=1\", \"saveEvalString\");"), 1);
    assert_eq!(
        int(
            &mut c,
            "studioTransOptions(\"optionsScroll1889\", \"query\", \"\", \"saveEvalString\");"
        ),
        1
    );
    assert!(text(
        &mut c,
        "global string $gSavedEvalString; $gSavedEvalString;"
    )
    .contains("useCameras="));
    assert_eq!(
        int(
            &mut c,
            "stlExportOptions(\"optionsScroll1889\", \"unknown\", \"\", \"\");"
        ),
        0
    );
}

#[test]
fn the_last_action_caddy_preset_and_ipr_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"storeLastAction\"; source \"storeCaddyAttribPreset\"; source \"stopIprRendering\"; source \"settingsSnapshot\";");
    ok(&mut c, "storeLastAction(\"polyCube\");");
    assert_eq!(
        text(&mut c, "global string $gLastAction; $gLastAction;"),
        "polyCube"
    );
    ok(
        &mut c,
        "polyCube -n caddyCube1889; storeCaddyAttribPreset(\"caddyCube1889\");",
    );
    assert_eq!(
        text(
            &mut c,
            "global string $gCaddyAttrPresetNodeType; $gCaddyAttrPresetNodeType;"
        ),
        "transform"
    );
    ok(&mut c, "stopIprRendering(\"\");");
    std::env::set_var("MAYA_APP_DIR", "/tmp/opencode");
    ok(&mut c, "settingsSnapshot();");
}

#[test]
fn the_smart_duplicate_and_display_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"smartDupProperties\"; source \"smartDupReset\"; source \"setDisplaySmoothness\"; source \"setPolyColorKeyframe\";");
    ok(
        &mut c,
        "window smartDupWin1889; columnLayout smartDupCol1889; smartDupProperties(0);",
    );
    assert!(flag(&mut c, "optionMenuGrp -exists smartDupGeoType;"));
    ok(&mut c, "smartDupReset();");
    assert!(flag(&mut c, "manipOptions -query -enableSmartExtrude;"));
    ok(
        &mut c,
        "polyCube -n smartCube1889; select -r smartCube1889.f[0]; setPolyColorKeyframe();",
    );
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1889.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
