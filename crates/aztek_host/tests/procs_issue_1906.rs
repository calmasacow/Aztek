//! The point/gear/ramp/rigid/square/stitch/transfer/view-colour pages, swatches and Alembic UI.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
fn take() -> serde_json::Value { serde_json::Value::Array(aztek_host::script_objects::take_template()) }
fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array().unwrap().iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
}
#[test]
fn the_attribute_pages_and_callbacks_run() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; window aeWin; columnLayout aeCol; createNode transform -n probe;");
    for p in ["AEpointConstraintTemplate", "AEpolyGearTemplate", "AErampShaderTemplate", "AErigidSolverTemplate",
        "AEsquareSrfTemplate", "AEstitchSrfTemplate", "AEtransferAttributesTemplate", "AEviewColorManagerTemplate"] {
        ok(&mut c, &format!("{p}(\"probe\");"));
        assert!(!take().as_array().unwrap().is_empty(), "{p}");
    }
    ok(&mut c, "addAttr -longName enableRestPosition -attributeType bool probe; AEenableRestPointCallback(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "restTranslate" && v["on"] == json!(true)));
    ok(&mut c, "addAttr -longName shadowMode -attributeType long probe; setAttr probe.shadowMode 1; AErampShaderCheckShadowMode(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "shadowColor" && v["on"] == json!(false)));
    ok(&mut c, "addAttr -longName cacheData -attributeType bool probe; checkRigidSolverIsDataCached(\"probe\");");
    ok(&mut c, "addAttr -longName continuityType1 -attributeType long probe; addAttr -longName continuityType2 -attributeType long probe; addAttr -longName continuityType3 -attributeType long probe; addAttr -longName continuityType4 -attributeType long probe; setAttr probe.continuityType2 2; curveFitCheckpointsControls(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "curveFitCheckpoints" && v["on"] == json!(false)));
    ok(&mut c, "addAttr -longName transferUVs -attributeType bool probe; addAttr -longName transferColors -attributeType bool probe; addAttr -longName sampleSpace -attributeType long probe; setAttr probe.sampleSpace 5; checkTransferAttributesSampleSpace(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "matchChoice" && v["on"] == json!(false)));
    ok(&mut c, "AEswatchDisplay(\"probe\");");
    assert!(take().as_array().unwrap().iter().any(|v| v["kind"] == "custom"));
    ok(&mut c, "AEshaderTypeNew(\"probe.message\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists typeMenu;"), json!(true));
    ok(&mut c, "AEshaderTypeReplace(\"probe.message\");");
    ok(&mut c, "addAttr -longName lutFile -dataType string probe; AElutFileNew(\"probe.lutFile\"); AElutFileReplace(\"probe.lutFile\");");
    assert_eq!(ok(&mut c, "control -exists lutFileField;"), json!(true));
    ok(&mut c, "deleteUI -window aeWin;");
}
#[test]
fn the_set_components_and_alembic_ui_run() {
    let mut c = Core::new();
    ok(&mut c, "source AEsetComponentsTemplate; createNode transform -n setProbe; addAttr -longName inputComponents -attributeType message setProbe; AEsetComponentsTemplate(\"setProbe\");");
    assert!(take().as_array().unwrap().iter().any(|v| v["kind"] == "custom"));
    ok(&mut c, "window setWin; columnLayout setCol; sc_aeLayout(\"setProbe.inputComponents\");");
    assert_eq!(ok(&mut c, "control -exists sc_setSelectionButtonAE;"), json!(true));
    ok(&mut c, "deleteUI -window setWin;");
    ok(&mut c, "source AlembicCreateUI; AlembicCreateUI();");
    ok(&mut c, "window alembicWin; menu alembicMenu; buildAlembicCacheMenu(\"alembicMenu\");");
    assert!(ok(&mut c, "menu -q -ni alembicMenu;").as_i64().unwrap() >= 5);
    ok(&mut c, "performAlembicHelp(); AlembicDeleteUI();");
}

#[test]
fn the_replace_node_and_menus_run() {
    let mut c = Core::new();
    ok(&mut c, "source replaceNode; createNode transform -n replFrom; createNode transform -n replTo;");
    ok(&mut c, "addAttr -longName testValue -attributeType double replFrom; addAttr -longName testValue -attributeType double replTo; setAttr replFrom.testValue 7;");
    ok(&mut c, "replaceNode(\"replFrom\", \"replTo\");");
    assert_eq!(ok(&mut c, "getAttr replTo.testValue;"), json!(7.0));

    ok(&mut c, "window swatchWin; columnLayout swatchCol; createNode lambert -n matSwatch;");
    ok(&mut c, "source AEswatchDisplay; AEswatchDisplayNew(\"matSwatch.message\"); AEswatchDisplayReplace(\"matSwatch.message\");");
    assert_eq!(ok(&mut c, "control -exists swatchDisplay;"), json!(true));
    assert_eq!(ok(&mut c, "text -q -label swatchLabel;"), json!("Material Sample"));
    ok(&mut c, "deleteUI -window swatchWin;");

    ok(&mut c, "source AEshaderTypeNew; window shaderWin; columnLayout shaderCol; createNode lambert -n shaderA; addAttr -longName keepMe -attributeType double shaderA; setAttr shaderA.keepMe 4;");
    ok(&mut c, "AEshaderTypeNew(\"shaderA.message\");");
    ok(&mut c, "AEshaderTypeReplace(\"shaderA.message\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists typeMenu;"), json!(true));
    ok(&mut c, "createNode lambert -n shaderB; addAttr -longName keepMe -attributeType double shaderB;");
    ok(&mut c, "AEshaderTypeDropCB(\"drag\", \"typeMenu\", {\"shaderB\"}, 0, 0, 0);");
    assert_eq!(ok(&mut c, "getAttr shaderB.keepMe;"), json!(4.0));
    ok(&mut c, "deleteUI -window shaderWin;");

    ok(&mut c, "source DynClothMenu; source DynFieldsSolverMenu; source DynParticlesMenu; source HotboxControlsMenu;");
    ok(&mut c, "window dynWin; menu dynMenu; DynClothMenu(\"dynMenu\");");
    assert!(ok(&mut c, "menu -q -ni dynMenu;").as_i64().unwrap() >= 8);
    ok(&mut c, "menu clothSub; DynCreateConvertOutputMenu(\"clothSub\"); DynCreateRestShapeMenu(\"clothSub\"); DynCreateNPaintPropertiesMenu(\"clothSub\", \"\", 0); DynCreateNPaintPropertiesMenu(\"clothSub\", \"\", 1); DynCreateNPaintPropertiesMenu(\"clothSub\", \"\", 2); DynCreateNPaintPropertiesMenu(\"clothSub\", \"\", 3);");
    assert!(ok(&mut c, "menu -q -ni clothSub;").as_i64().unwrap() >= 10);
    ok(&mut c, "menu fieldMenu; DynFieldsSolverMenu(\"fieldMenu\");");
    assert!(ok(&mut c, "menu -q -ni fieldMenu;").as_i64().unwrap() >= 8);
    ok(&mut c, "menu assignMenu; DynCreateAssignNSolverMenu(\"assignMenu\"); menu startMenu; DynCreateStartStateMenu(\"startMenu\"); createRigidSolverList(\"assignMenu\");");
    assert!(ok(&mut c, "menu -q -ni startMenu;").as_i64().unwrap() >= 5);
    ok(&mut c, "menu particleMenu; DynParticlesMenu(\"particleMenu\");");
    assert!(ok(&mut c, "menu -q -ni particleMenu;").as_i64().unwrap() >= 8);
    ok(&mut c, "NParticlesCreateOptions(\"particleMenu\"); updateNParticleStyleMenu(\"particleMenu\"); optionVar -sv NParticleStyle Balls; styleLabel(); updateNParticleStyleMenu(\"particleMenu\");");
    assert_eq!(ok(&mut c, "styleLabel();"), json!("Style: Balls"));
    ok(&mut c, "menu hotMenu; HotboxControlsMenu(\"hotMenu\");");
    assert!(ok(&mut c, "menu -q -ni hotMenu;").as_i64().unwrap() >= 8);
    ok(&mut c, "menu hotStyle; buildHotboxStyleMenu(\"hotStyle\"); menu hotWinOpts; buildWinOptions(\"hotWinOpts\");");
    ok(&mut c, "updateHotboxOptionVarSettings(); toggleMainMenubar(1); toggleMainMenubar(0);");
    assert_eq!(ok(&mut c, "optionVar -q mainWindowMenubarVis;"), json!(0));
    ok(&mut c, "deleteUI -window dynWin;");
}
