//! The #1894 multi-procedure batch: UV tool sheets, AE note pages and page templates.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
fn take() -> serde_json::Value { serde_json::Value::Array(aztek_host::script_objects::take_template()) }
fn dim(t: &serde_json::Value, attr: &str) -> Option<bool> {
    t.as_array().unwrap().iter().rev().find(|v| v["attr"] == attr).and_then(|v| v["on"].as_bool())
}
#[test]
fn the_constraint_and_editor_pages_run() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; window ae1894; columnLayout ae1894Col; createNode transform -n probe; addAttr -longName goalWeight -attributeType double -multi probe; addAttr -longName maya2016SP3 -attributeType bool probe;");
    for p in ["AEaimConstraintTemplate", "AEnormalConstraintTemplate", "AEbevelPlusTemplate",
        "AEbulletRigidBodyShapeTemplate", "AEhyperLayoutTemplate",
        "AEmakeIllustratorCurvesTemplate", "AEpointEmitterTemplate", "AEpolyBevel3Template", "AEscriptTemplate"] {
        ok(&mut c, &format!("{p}(\"probe\");"));
        assert!(!take().as_array().unwrap().is_empty(), "{p}");
    }
    ok(&mut c, "source AEdynObjectGoalWeightNew; AEdynObjectGoalWeightNew(\"probe.goalWeight\");");
    assert_eq!(ok(&mut c, "control -exists goalWeightSlider;"), json!(true));
    ok(&mut c, "AEdynObjectGoalWeightReplace(\"probe.goalWeight\");");
    ok(&mut c, "source AEanimCurveCommon; AEanimCurveCommon(\"probe\");");
    assert!(take().as_array().unwrap().iter().any(|v| v["kind"] == "beginLayout"));

    // Dimming callbacks keep their control state.
    ok(&mut c, "addAttr -longName enableRestPosition -attributeType bool probe; addAttr -longName restRotate -attributeType double3 probe;");
    ok(&mut c, "AEenableRestAimCallback(\"probe\"); AEenableRestNormalCallback(\"probe\");");
    let t = take();
    assert_eq!(dim(&t, "restRotate"), Some(true));
    ok(&mut c, "addAttr -longName shadowMode -attributeType long probe;");
    ok(&mut c, "addAttr -longName autoFit -attributeType bool probe; addAttr -longName roundness -attributeType double probe; setAttr probe.autoFit 1; checkPolyBevelAutoFit(\"probe\");");
    assert_eq!(dim(&take(), "roundness"), Some(true));
    ok(&mut c, "addAttr -longName offsetAsFraction -attributeType bool probe; setAttr probe.offsetAsFraction 1; checkPolyBevelOffsetAsFraction(\"probe\");");
    let t = take();
    assert_eq!(dim(&t, "offset"), Some(true));
    assert_eq!(dim(&t, "fraction"), Some(false));

    // World-up and refit controls on real constraint nodes.
    ok(&mut c, "addAttr -longName worldUpType -attributeType long probe; createNode aimConstraint -n aim1; createNode normalConstraint -n norm1;");
    ok(&mut c, "AEaimConstraintWorldUpControls(\"probe\"); AEnormalConstraintWorldUpControls(\"probe\");");
    ok(&mut c, "AEaimConstraintWorldUpObjectNew(\"aim1.worldUpMatrix\"); AEaimConstraintWorldUpObjectReplace(\"aim1.worldUpMatrix\");");
    ok(&mut c, "AEnormalConstraintWorldUpObjectNew(\"norm1.worldUpMatrix\"); AEnormalConstraintWorldUpObjectReplace(\"norm1.worldUpMatrix\");");
    ok(&mut c, "textFieldGrp -e -text probe AEaimConstraintWorldUpObjectField; textFieldGrp -e -text probe AEnormalConstraintWorldUpObjectField;");
    ok(&mut c, "AEaimConstraintWorldUpObjectControlProc(\"aim1\", \"AEaimConstraintWorldUpObjectField\"); AEnormalConstraintWorldUpObjectControlProc(\"norm1\", \"AEnormalConstraintWorldUpObjectField\");");
    ok(&mut c, "AEaimConstraintWorldUpObjectScriptJobProc(\"aim1\", \"AEaimConstraintWorldUpObjectField\"); AEnormalConstraintWorldUpObjectScriptJobProc(\"norm1\", \"AEnormalConstraintWorldUpObjectField\");");

    // Bevel side/cap callbacks and the polygon output dimming.
    ok(&mut c, "addAttr -longName numberOfSides -attributeType long probe; addAttr -longName capSides -attributeType long probe; addAttr -longName outputPoly -attributeType message probe;");
    ok(&mut c, "AEbpSideNew(\"Bevel\", \"probe.numberOfSides\"); AEbpSideReplace(\"Bevel\", \"probe.numberOfSides\");");
    ok(&mut c, "AEbpCapSideNew(\"Cap\", \"probe.capSides\"); AEbpCapSideReplace(\"Cap\", \"probe.capSides\");");
    ok(&mut c, "AEbpSideCheckBoxChange(\"AEbpCheckBoxGrpBevel\", \"probe.numberOfSides\"); AEbpFormatControls(\"probe\");");

    // Bullet input, refit and collider helpers.
    ok(&mut c, "addAttr -longName inMesh -attributeType message probe; AEbulletInputMeshNew(\"Input Mesh\", \"probe.inMesh\"); AEbulletInputMeshReplace(\"Input Mesh\", \"probe.inMesh\");");
    ok(&mut c, "AErefitButtonNew(\"xprobe\"); AErefitButtonReplace(\"xprobe\"); refitCollisionShape(\"probe\"); callUpdateColliderUI(\"probe\");");

    // Dynamic goal-weight attributes and status.
    ok(&mut c, "addPerParticleGoalPointAttr(\"probe\"); updateGoalWeight(\"probe\"); updatePerParticleGoalPointAttr(\"probe\"); dynSetStatus(1, \"probe\", 0); removePerParticleGoalPointAttr(\"probe\");");
    ok(&mut c, "addAttr -longName weightedTangents -attributeType bool probe; checkBoxGrp animWeight; AEupdateWeightOptionGrp(\"\", \"animWeight\", \"probe\"); animCurveExpand_CB(\"animCurveTL\");");

    // Hypergraph image and Illustrator file rows.
    ok(&mut c, "addAttr -longName imageName -dataType string probe; AEhyperLayoutImageNameNew(\"probe.imageName\"); AEhyperLayoutImageNameReplace(\"probe.imageName\"); AEhyperLayoutUpdateImageName(\"probe.imageName\");");
    ok(&mut c, "loadHyperGraphImageCallback(\"probe.imageName\", \"image.png\", \"png\"); loadHyperGraphImageCB(\"image.png\"); loadHyperGraphImage(\"probe.imageName\");");
    ok(&mut c, "addAttr -longName illustratorFilename -dataType string probe; AEaiFileNameNew(\"probe.illustratorFilename\"); AEaiFileNameReplace(\"probe.illustratorFilename\"); AEaiFileNameReload(\"probe.illustratorFilename\"); AEaiFileNameReloadReplace(\"probe.illustratorFilename\");");
    ok(&mut c, "AEassignAIfilenameCB(\"probe.illustratorFilename\", \"art.ai\", \"ai\"); illustratorCurvesFileBrowser(\"AEassignAIfilenameCB probe.illustratorFilename\");");

    // Point emitter UV set and volume dimming.
    ok(&mut c, "addAttr -longName sweptGeometry -attributeType message probe; AEemitterAddUvSet(\"probe.emitOrigin\"); AEemitterReplaceUvSet(\"probe.emitOrigin\");");
    ok(&mut c, "addAttr -longName emitterType -attributeType long probe; dimVolumeAttributesByShape(\"probe\");");

    // Remaining poly bevel callbacks.
    ok(&mut c, "addAttr -longName chamfer -attributeType bool probe; addAttr -longName mitering -attributeType long probe; addAttr -longName filterEdgesByAngle -attributeType bool probe; addAttr -longName mergeVertices -attributeType bool probe;");
    ok(&mut c, "setAttr probe.chamfer 1; checkPolyBevelChamfer(\"probe\"); setAttr probe.mitering 4; checkPolyBevelMitering(\"probe\"); aeBevelFilterByAngleChanged(\"probe\"); setAttr probe.mergeVertices 1; checkPolyBevelMergeVertices(\"probe\");");

    // Script-node before/after fields.
    ok(&mut c, "addAttr -longName before -dataType string probe; addAttr -longName after -dataType string probe; setAttr -type string probe.before \"print 1\"; setAttr -type string probe.after \"print 2\";");
    ok(&mut c, "AEbeforeScriptFieldNew(\"probe.before\"); AEafterScriptFieldNew(\"probe.after\"); AEbeforeScriptFieldReplace(\"probe.before\"); AEafterScriptFieldReplace(\"probe.after\"); AEbeforeScriptFieldUpdate(\"probe.before\"); AEafterScriptFieldUpdate(\"probe.after\");");

    ok(&mut c, "addAttr -longName cycleEmission -attributeType long probe;");
    ok(&mut c, "setAttr probe.emitterType 1; setAttributeDimming(\"probe\"); dimCycleInterval(\"probe\");");
    let t = take();
    assert_eq!(dim(&t, "spread"), Some(true));
    assert_eq!(dim(&t, "cycleInterval"), Some(true));
    ok(&mut c, "addAttr -longName inheritOpacity -attributeType bool probe; setAttr probe.inheritOpacity 1; checkInheritOpacity(\"probe\");");
    assert_eq!(dim(&take(), "useLuminance"), Some(false));

    ok(&mut c, "addAttr -longName curveColor -attributeType double3 probe; AEcurveColorNew(\"probe.curveColor\"); AEcurveColorReplace(\"probe.curveColor\");");
    assert_eq!(ok(&mut c, "control -exists AEcurveColorSlider;"), json!(true));
    ok(&mut c, "AEanimCurveNew(\"probe.weightedTangents\"); AEanimCurveReplace(\"probe.weightedTangents\");");
    assert_eq!(ok(&mut c, "control -exists AEanimCurveWeighted;"), json!(true));
    ok(&mut c, "deleteUI -window ae1894;");
}

#[test]
fn the_notes_and_tool_sheets_run() {
    let mut c = Core::new();
    ok(&mut c, "source updateAE; source texCutContextValues; source texSculptCacheContextProperties;");
    ok(&mut c, "window notesWin; columnLayout notesCol; button AEselectButton; button AEcopyButton;");
    ok(&mut c, "text AENotesTextLabel; text AENotesTextLabel2; scrollField AENotesScrollField;");
    ok(&mut c, "createNode transform -n noted; addAttr -longName notes -dataType string noted; setAttr -type string noted.notes \"first\";");
    ok(&mut c, "updateAENotes(\"noted\", \"notes\");");
    assert_eq!(ok(&mut c, "scrollField -q -text AENotesScrollField;"), json!("first"));
    ok(&mut c, "commitAENotes(\"noted\"); updateAENotesStatus(\"noted\", \"notes\");");
    ok(&mut c, "updateAE(\"noted\");");
    let _ = ok(&mut c, "getUpdateAENotesChangeCmd(\"noted\", \"notes\", \"nts\", \"string\");");
    let _ = ok(&mut c, "getUpdateAENotesStatusCmd(\"noted\", \"notes\");");
    ok(&mut c, "killScriptJobAENotes(); setupScriptJobAENotes(\"noted\", \"notes\");");
    let c1 = ok(&mut c, "getUpdateAENotesChangeCmd(\"noted\", \"notes\", \"nts\", \"string\");");
    assert!(c1.as_str().unwrap().contains("setNotesAttribute"));
    ok(&mut c, "deleteUI -window notesWin;");

    // Cut/Sew and sculpt sheets: callbacks update the context or option variables.
    ok(&mut c, "window toolWin; columnLayout toolCol; toolPropertyWindow -e -location toolCol -resetButton toolReset; button toolReset;");
    ok(&mut c, "floatSliderGrp -v 0.2 texCutEdgeSelectionSensitiveItem; floatSliderGrp texSewBrushSizeItem;");
    ok(&mut c, "checkBoxGrp texCutSteadyStroke; floatSliderGrp texCutSteadyStrokeDistance; floatSliderGrp texCutMoveRatio; checkBoxGrp texCutDisplayShellBorder_CBG;");
    ok(&mut c, "texCutContextValues(\"texCutContext\");");
    ok(&mut c, "texCutEdgeSelectionSensitiveCB(\"toolCol\", \"texCutContext\"); texSewBrushSizeCB(\"toolCol\", \"texCutContext\");");
    ok(&mut c, "texCutSteadyStrokeCB(\"toolCol\", \"texCutContext\"); texCutSteadyStrokeDistanceCB(\"toolCol\", \"texCutContext\");");
    ok(&mut c, "texCutMoveRatioCB(\"toolCol\", \"texCutContext\"); texCutDisplayShellBorderCB(\"toolCol\", \"texCutContext\");");
    ok(&mut c, "texCutContextValues_ResetTool(\"texCutContext\");");

    ok(&mut c, "optionMenuGrp texSculptCacheFalloffType_OMG; menuItem; menuItem; menuItem;");
    ok(&mut c, "optionMenuGrp texSculptGrabDirection_OMG; menuItem; menuItem; menuItem;");
    ok(&mut c, "optionMenuGrp texSculptPaintMethod_OMG; menuItem; menuItem;");
    ok(&mut c, "texSculptCacheContextSetFalloffType(\"tool\"); texSculptCacheContextSetGrabDirection(\"tool\"); texSculptCacheContextSetPaintMethod(\"tool\");");
    ok(&mut c, "texSculptCacheContextSetSize(0.5, \"tool\"); texSculptCacheContextSetUnfoldBrushSize(0.5); texSculptCacheContextSetSymmetrizeUVBrushSize(0.5);");
    ok(&mut c, "falloffCurve -asString \"0 0 1 1\" texSculptFalloffCurve; saveTexCustomCurve(\"texSculptCacheContext\"); deleteUI -window toolWin;");
}

#[test]
fn the_texture_toolbar_and_unfold_panel_run() {
    let mut c = Core::new();
    ok(&mut c, "source textureWindowToolbar; source uvTkBuildUnfoldOptions;");
    ok(&mut c, "window tbWin; formLayout tbForm; textureWindow texWin; button tbA; button tbB;");
    ok(&mut c, "textureWindowToolbar(\"toolBar\", \"texWin\", \"texCmd\");");
    assert_eq!(ok(&mut c, "control -exists imageChannelButton;"), json!(true));
    ok(&mut c, "switchColorChannel(\"texWin\"); setChannelButtonImage(\"texWin\");");
    ok(&mut c, "uvTbImageDimmingCallback(); uvTbImageDimmingChangedCallback();");
    ok(&mut c, "uvTbUpdateTextureItems(\"texWin\");");
    ok(&mut c, "textureWindowCreateToolbar_toggleIcons(1, \"tbForm\", \"othersLayoutCollapse\", \"uvTbShowStatusOthers\");");
    ok(&mut c, "window tbMenuWin; menu tbMenu; uvTbBuildTextureMenu(\"tbMenu\", \"texWin\");");
    ok(&mut c, "textureWindowCreateToolbar_toggleIcons(0, \"tbForm\", \"othersLayoutCollapse\", \"uvTbShowStatusOthers\"); textureWindowCreateToolbar_toggleIcons(1, \"tbForm\", \"othersLayoutCollapse\", \"uvTbShowStatusOthers\");");
    ok(&mut c, "deleteUI -window tbMenuWin; deleteUI -window tbWin;");

    ok(&mut c, "window uvTkWin; columnLayout uvTkCol;");
    let layout = ok(&mut c, "uvTkBuildUnfoldOptions(\"uvTkCol\");");
    assert!(ok(&mut c, &format!("control -exists {};", layout.as_str().unwrap())).as_bool().unwrap());
    ok(&mut c, "uvTkSetUnfoldOptionVars(1); uvTkUpdateUnfoldOptions();");
    ok(&mut c, "uvTkToggleStraightenDirection(\"U\", 1); uvTkToggleStraightenDirection(\"V\", 0);");
    ok(&mut c, "polyPlane -w 1 -h 1 -sx 1 -sy 1 -n uvPlane; select uvPlane; uvTkUpdateStraightenTolerance(); uvTkDoStraightenShell(); uvTkDoStraightenUVs();");
    ok(&mut c, "uvTkDoUnfoldAlong(1);");
    ok(&mut c, "deleteUI -window uvTkWin;");
}
