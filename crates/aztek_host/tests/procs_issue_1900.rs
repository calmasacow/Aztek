//! The #1900 multi-procedure batch: UV editor options, tool sheets and AE templates.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
fn take() -> serde_json::Value { serde_json::Value::Array(aztek_host::script_objects::take_template()) }
fn dim(t: &serde_json::Value, attr: &str) -> Option<bool> {
    t.as_array().unwrap().iter().rev().find(|v| v["attr"] == attr).and_then(|v| v["on"].as_bool())
}
#[test]
fn the_uv_editor_options_run() {
    let mut c = Core::new();
    ok(&mut c, "source performTextureViewCheckerMapOptions; source performTextureViewUVStatisticsHUDOptions;");
    ok(&mut c, "window uvOptWin; formLayout uvOptForm;");
    ok(&mut c, "tvCheckerSetup(\"uvOptWin\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q tvCheckerResOptVar;"), json!(6));
    ok(&mut c, "onCheckerColorModeChanged(); onCheckerResChanged(); callbackTexWindowEditorCheckerDensityChanged(); tvCheckerCallback(\"uvOptWin\", 0);");
    ok(&mut c, "optionVar -iv tvCheckerResOptVar 6;");
    let cmd = ok(&mut c, "performTextureViewCheckerMapOptions(2);");
    assert!(cmd.as_str().unwrap().contains("-checkerDensity 64"));
    ok(&mut c, "tvCheckerMapOptions(); tvCheckerSetup(\"uvOptWin\", 0);");

    ok(&mut c, "textureViewUVStatisticsHUDSetOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q texUVSttHUDUVShellCount;"), json!(1));
    ok(&mut c, "window uvStatsWin; columnLayout uvStatsCol; textureViewUVStatisticsHUDOptionsUI(); TextureViewUVStatisticsHUDSetup(\"uvStatsCol\", 1);");
    ok(&mut c, "TextureViewUVStatisticsHUDCallback(\"uvStatsCol\", 0); textureViewUVStatisticsHUDOptions();");
    let cmd = ok(&mut c, "performTextureViewUVStatisticsHUDOptions(2);");
    assert!(cmd.as_str().unwrap().contains("-displayUVShellCountHUD 1"));
    ok(&mut c, "deleteUI -window uvStatsWin; deleteUI -window uvOptWin;");
}

#[test]
fn the_tool_sheets_and_curve_colors_run() {
    let mut c = Core::new();
    ok(&mut c, "source polyCutUVOptionsPopup; source propModProperties; source relaxInitialState;");
    ok(&mut c, "source showCurveColorWindow; source textureLatticeDeformValues; source textureSmudgeUVValues; source typeManipulatorToolScript; source webBrowserPanel;");
    ok(&mut c, "polyPlane -w 1 -h 1 -sx 1 -sy 1 -n cutPlane; select cutPlane;");
    ok(&mut c, "window cutWin; menu cutMenu;");
    ok(&mut c, "commonSelectionConstraintsPopupMenus(); polyCutUVMirrorTopoPopup(); cutUVToolDoCutUVs(); cutUVToolDoSewUVs(); cutUVToolDoUnfoldLayoutUVs(); polyCutUVOptionsPopup();");
    ok(&mut c, "deleteUI -window cutWin;");

    ok(&mut c, "window propWin; columnLayout propCol; toolPropertyWindow -e -location propCol;");
    ok(&mut c, "popupMenu animCurvePopup; popupMenu animCurveParamPopup; popupMenu nurbsCurvePopup;");
    ok(&mut c, "createNode animCurveTL -n animCurveTL1; createNode nurbsCurve -n curve1;");
    ok(&mut c, "createAnimCurvesPopup(); createAnimCurvesParamPopup(); createNurbsCurvesPopup();");
    ok(&mut c, "propModProperties(); propModSpaceCallback(1); propModSpaceCallback(2); propModTypeCallback(1); propModTypeCallback(3); propModTypeCallback(5);");
    ok(&mut c, "deleteUI -window propWin;");

    ok(&mut c, "setNClothPlayObjects(0.5, 1); nClothPlayAdvance(); nClothPlayRemoveObjects(); nClothPlayStop(); relaxInitialState(0, 0.0, 0); relaxInitialStateWithStopButton(0);");

    ok(&mut c, "window ccWin; columnLayout ccCol; textScrollList ccList; colorSliderGrp ccEd; button ccAdd; button ccRemove;");
    ok(&mut c, "curveColorWindowAdd(\"\", \"ccList\", \"ccEd\", \"ccRemove\"); curveColorWindowSelect(\"ccList\", \"ccEd\", \"ccRemove\");");
    ok(&mut c, "curveColorWindowColorChanged(\"ccEd\"); curveColorWindowUpdate(\"ccList\", \"ccEd\", \"ccRemove\"); curveColorWindowRemove(\"ccList\", \"ccRemove\");");
    ok(&mut c, "deleteUI -window ccWin; showCurveColorWindow(\"\");");
    assert_eq!(ok(&mut c, "window -exists curveColorWindow;"), json!(true));
    ok(&mut c, "deleteUI curveColorWindow;");

    ok(&mut c, "window latWin; columnLayout latCol; toolPropertyWindow -e -location latCol;");
    ok(&mut c, "intSliderGrp texLatticeDeformRows; intSliderGrp texLatticeDeformColumns; floatSliderGrp texLatticeDeformEnvelope; checkBoxGrp texLatticeDeformUseBoundRect; checkBoxGrp texLatticeDeformShowMoveManipulator; radioButtonGrp -nrb 2 texLatSnapMode;");
    ok(&mut c, "texLatticeDeformContext latticeCtx; texLatticeDeformContext -e -latticeRows 3 -latticeColumns 4 -envelope 0.5 -ubr 1 -smm 1 -snapPixelMode 1 latticeCtx;");
    ok(&mut c, "textureLatticeDeformRowChange(\"latCol\", \"latticeCtx\"); textureLatticeDeformColumnChange(\"latCol\", \"latticeCtx\"); textureLatticeDeformEnvelopeChange(\"latCol\", \"latticeCtx\"); textureLatticeDeformUseBoundChange(\"latCol\", \"latticeCtx\"); textureLatticeShowMoveManipulatorChange(\"latCol\", \"latticeCtx\"); textureLatticeDeformValues(\"latticeCtx\");");
    ok(&mut c, "deleteUI -window latWin;");

    ok(&mut c, "window smudgeWin; columnLayout smudgeCol; toolPropertyWindow -e -location smudgeCol;");
    ok(&mut c, "optionMenuGrp textureSmudgeEffectType; menuItem -l \"Smudge\"; optionMenuGrp textureSmudgeFunctionType; menuItem -l \"Linear\"; floatSliderGrp textureSmudgeSmudgeSize; floatSliderGrp textureSmudgePressure; checkBoxGrp textureSmudgeMiddleButton;");
    ok(&mut c, "texSmudgeUVContext smudgeCtx; texSmudgeUVContext -e -effectType smudge -functionType linear -radius 0.5 -pressure 0.5 -smudgeIsMiddle 1 smudgeCtx;");
    ok(&mut c, "texSmudgeUVEffectTypeCB(\"smudgeCol\", \"smudgeCtx\"); texSmudgeUVFunctionTypeCB(\"smudgeCol\", \"smudgeCtx\"); texSmudgeUVRadiusCB(\"smudgeCol\", \"smudgeCtx\"); texSmudgeUVPressureCB(\"smudgeCol\", \"smudgeCtx\"); texSmudgeUVMiddleCB(\"smudgeCol\", \"smudgeCtx\"); textureSmudgeUVValues(\"smudgeCtx\");");
    ok(&mut c, "deleteUI -window smudgeWin;");

    ok(&mut c, "window typeWin; columnLayout typeCol; toolPropertyWindow -e -location typeCol;");
    ok(&mut c, "createNode transform -n typeProbe; addAttr -longName positionAdjust -attributeType double3 typeProbe; addAttr -longName scaleAdjust -attributeType double3 typeProbe; select typeProbe;");
    assert_eq!(ok(&mut c, "typeTRSTool_GetFirstSelectedTypeNode();"), json!(""));
    ok(&mut c, "typeTRSToolProperties(); typeTRSToolValues(\"typeTRSTool\"); typeTRSTool_ResetCurrent(); typeTRSTool_ResetAllCurrent(); ChangedTypeManipMode(\"typeProbe\");");
    ok(&mut c, "deleteUI -window typeWin;");

    ok(&mut c, "window webWin; columnLayout webCol; scriptedPanelType -unique webBrowserPanel; scriptedPanel -type webBrowserPanel -label Browser webBrowserPanel1;");
    ok(&mut c, "createWebBrowserPanel(\"webBrowserPanel1\"); addWebBrowserPanel(\"webBrowserPanel1\"); saveStateWebBrowserPanel(\"webBrowserPanel1\"); showWebBrowserPanel(\"https://example.com\"); removeWebBrowserPanel(\"webBrowserPanel1\"); deleteWebBrowserPanel(\"webBrowserPanel1\");");
    ok(&mut c, "deleteUI -window webWin;");
}

#[test]
fn the_ae_templates_run() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; window ae1900; columnLayout ae1900Col; createNode transform -n air; createNode transform -n blend; createNode transform -n collection; createNode transform -n layer; createNode transform -n floor; createNode transform -n hik;");
    ok(&mut c, "source AEairFieldTemplate; source AEblendColorSetsTemplate; source AEcollectionTemplate; source AEdisplayLayerNoScroll; source AEhikFloorContactMarkerTemplate; source AEHIKProperty2StateTemplate;");
    for p in ["AEairFieldTemplate", "AEblendColorSetsTemplate", "AEcollectionTemplate", "AEdisplayLayerNoScroll",
        "AEhikFloorContactMarkerTemplate", "AEHIKProperty2StateTemplate"] {
        let node = match p {
            "AEairFieldTemplate" => "air", "AEblendColorSetsTemplate" => "blend", "AEcollectionTemplate" => "collection",
            "AEdisplayLayerNoScroll" => "layer", "AEhikFloorContactMarkerTemplate" => "floor", _ => "hik",
        };
        ok(&mut c, &format!("{p}(\"{node}\");"));
        assert!(!take().as_array().unwrap().is_empty(), "{p}");
    }
    ok(&mut c, "addAttr -longName enableSpread -attributeType bool air; checkEnableSpread(\"air\");");
    assert_eq!(dim(&take(), "spread"), Some(true));
    ok(&mut c, "addAttr -longName inheritVelocity -attributeType double air; addAttr -longName speed -attributeType double air; addAttr -longName magnitude -attributeType double air; addAttr -longName inheritRotation -attributeType bool air; addAttr -longName componentOnly -attributeType bool air; addAttr -longName maxDistance -attributeType double air; addAttr -longName spread -attributeType double air; AEairPresets(\"air\", 3);");
    assert_eq!(ok(&mut c, "getAttr air.maxDistance;"), json!(20.0));
    ok(&mut c, "AEairPresetsNew(\"air.speed\"); AEairPresetsReplace(\"air.speed\");");

    ok(&mut c, "addAttr -longName blendFunc -attributeType long blend; for ($i in {1,2,3,4}) { addAttr -longName (\"blendWeight\" + $i) -attributeType double blend; }");
    ok(&mut c, "setAttr blend.blendFunc 6; AEblendColorSetsDimWeights(\"blend\");");
    assert_eq!(dim(&take(), "blendWeightD"), Some(false));
    ok(&mut c, "addAttr -longName baseColorName -dataType string blend; addAttr -longName srcColorName -dataType string blend; setAttr -type string blend.baseColorName \"a\"; setAttr -type string blend.srcColorName \"b\";");
    ok(&mut c, "AEblendColorSetsSwapSets(\"blend.baseColorName\", \"blend.srcColorName\"); AEblendColorSetsSwapReplace(\"blend.baseColorName\", \"blend.srcColorName\"); AEblendColorSetsSwapCmd(\"blend.baseColorName\", \"blend.srcColorName\");");
    assert_eq!(ok(&mut c, "getAttr blend.baseColorName;"), json!("b"));

    ok(&mut c, "addAttr -longName selector -attributeType message collection; createNode transform -n sel1; addAttr -longName pattern -dataType string sel1; addAttr -longName staticSelection -dataType string sel1; connectAttr sel1.message collection.selector; AEcollectionSelectorNew(\"collection.selector\"); AEcollectionSelectorReplace(\"collection.selector\"); AEcollectionPatternChange(\"sel1.pattern\"); AEcollectionStaticSelectionChange(\"sel1.staticSelection\");");
    ok(&mut c, "addAttr -longName identification -attributeType long layer; AEdisplayLayerNoScroll(\"layer\"); displayLayerNumberNew(\"layer.identification\"); displayLayerNumberReplace(\"layer.identification\"); changeDisplayLayerNumber(\"layer\", \"layer.identification\"); updateDisplayLayerNumber(\"layer\", \"layer.identification\");");

    ok(&mut c, "for ($p in {\"feet\",\"hands\",\"toes\",\"fingers\"}) { addAttr -longName ($p + \"Contact\") -attributeType bool floor; } AEfeetFloorEnable(\"floor\"); AEhandsFloorEnable(\"floor\"); AEtoesFloorEnable(\"floor\"); AEfingersFloorEnable(\"floor\");");
    assert_eq!(dim(&take(), "footHeight"), Some(true));
    ok(&mut c, "addAttr -longName LeftLegRollEx -attributeType double hik; addAttr -longName CtrlPullHead -attributeType double hik; addAttr -longName RollExtractionMode -attributeType long hik; AEHIKrollExtractionNew(\"Roll\", \"hik.LeftLegRollEx\"); AEHIKrollExtractionReplace(\"hik.LeftLegRollEx\"); AEHIKPropStateRemapNew(\"Pull\", \"hik.CtrlPullHead\"); AEHIKPropStateRemapReplace(\"hik.CtrlPullHead\");");
    ok(&mut c, "deleteUI -window ae1900;");
}
