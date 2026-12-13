//! The A–F Attribute Editor templates: pages, operation controls and dimming callbacks.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
fn take() -> serde_json::Value { serde_json::Value::Array(aztek_host::script_objects::take_template()) }
fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array().unwrap().iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
}
#[test]
fn the_pages_and_callbacks_run() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; window aePageWin; columnLayout aePageCol; createNode transform -n probe;");
    for p in ["AEclipSchedulerTemplate", "AEcloseCurveTemplate", "AEcloseSurfaceTemplate", "AEcolorCompositeTemplate",
        "AEcolorLogicTemplate", "AEcolorMathTemplate", "AEdefaultLightListTemplate", "AEdragFieldTemplate",
        "AEextendCurveTemplate", "AEextendSurfaceTemplate", "AEffBlendSrfTemplate", "AEfilterEulerTemplate",
        "AEfloatCompositeTemplate", "AEfloatLogicTemplate"] {
        ok(&mut c, &format!("{p}(\"probe\");"));
        let t = take();
        assert!(!t.as_array().unwrap().is_empty(), "{p} page");
    }
    ok(&mut c, "source AEdependNodeTemplate; AEdependNodeTemplate(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["kind"] == "beginLayout" && v["title"] == "UUID"));

    ok(&mut c, "addAttr -longName preserveShape -attributeType long probe; addAttr -longName blendKnotInsertion -attributeType bool probe;");
    ok(&mut c, "setAttr probe.preserveShape 2; closeCurveMethodControls(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "blendBias" && v["on"] == json!(false)));
    ok(&mut c, "closeSurfaceMethodControls(\"probe\"); closeSurfaceBlendKnotInsertionControls(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "parameter" && v["on"] == json!(true)));

    ok(&mut c, "addAttr -longName useDirection -attributeType bool probe; addAttr -longName inheritVelocity -attributeType double probe;");
    ok(&mut c, "setAttr probe.useDirection 1; setAttr probe.inheritVelocity 0; checkUseDirection(\"probe\"); AEdragCheckInheritVelocity(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "direction" && v["on"] == json!(false)));
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "motionAttenuation" && v["on"] == json!(true)));

    ok(&mut c, "addAttr -longName extendMethod -attributeType long probe; addAttr -longName join -attributeType bool probe;");
    ok(&mut c, "setAttr probe.extendMethod 2; extendCurveMethodControls(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "inputPoint" && v["on"] == json!(false)));
    ok(&mut c, "extendSurfaceMethodControls(\"probe\"); extendCurveJoinControls(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "removeMultipleKnots" && v["on"] == json!(true)));

    ok(&mut c, "addAttr -longName autoNormal -attributeType bool probe; addAttr -longName autoAnchor -attributeType bool probe;");
    ok(&mut c, "ffBlendAutoDirControls(\"probe\"); ffBlendAutoAnchorControls(\"probe\");");
    let t = take();
    assert_eq!(controls(&t).len(), 0);
    ok(&mut c, "addAttr -longName enableInitialRotation -attributeType bool probe; addAttr -longName smooth -attributeType long probe;");
    ok(&mut c, "checkFilterEulerEnableInitialRotation(\"probe\"); setAttr probe.smooth 3; checkFilterEulerSmooth(\"probe\");");
    let t = take();
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "initialRotation" && v["on"] == json!(true)));
    assert!(t.as_array().unwrap().iter().any(|v| v["attr"] == "weight" && v["on"] == json!(false)));

    ok(&mut c, "AEcolorRemapNew(\"probe.outColor\");");
    assert_eq!(ok(&mut c, "control -exists colorRemapControl;"), json!(true));
    ok(&mut c, "AEcolorRemapReplace(\"probe.outColor\");");
    ok(&mut c, "AEmakeLightLinkTool(); AEreplaceLightLinkTool();");
    assert_eq!(ok(&mut c, "control -exists lightLinkButton;"), json!(true));
    ok(&mut c, "deleteUI -window aePageWin;");
}
