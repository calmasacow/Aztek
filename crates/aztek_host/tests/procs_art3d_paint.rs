//! The 3D paint helpers that work without a paint context: the switch node walk and the background mode callback.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn a_switch_walk_keeps_only_the_intermediate_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback;");
    ok(&mut c, "shadingNode -asTexture file -n switchTex; shadingNode -asUtility multiplyDivide -n switchMid;");
    ok(&mut c, "createNode network -n switchNet; addAttr -longName in1 -attributeType float switchNet; addAttr -longName in2 -attributeType float switchNet;");
    ok(&mut c, "connectAttr switchTex.outAlpha switchMid.input1X; connectAttr switchMid.outputX switchNet.in1; connectAttr switchTex.outAlpha switchNet.in2;");
    let nodes = ok(&mut c, "art3dPaintHandleSwitchNodes(\"switchNet.in1\");");
    assert!(nodes.to_string().contains("switchMid"), "{nodes}");
    assert!(!nodes.to_string().contains("switchTex"), "{nodes}");
}

#[test]
fn the_custom_background_field_follows_its_menu() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback; window art3dBgWin;");
    ok(&mut c, "optionMenuGrp -label \"Mode\" art3dPaintConvertSolidBckMode;");
    ok(&mut c, "menuItem -label \"Shader default\"; menuItem -label \"Custom color\"; menuItem -label \"Extend Edge Color\";");
    ok(&mut c, "colorSliderGrp -label \"Colour\" art3dPaintConvertSolidBckColor;");
    ok(&mut c, "optionMenuGrp -edit -select 1 art3dPaintConvertSolidBckMode; art3dPaintConvertSolidBackModeCB();");
    assert_eq!(ok(&mut c, "control -q -en art3dPaintConvertSolidBckColor;"), json!(false));
    ok(&mut c, "optionMenuGrp -edit -select 2 art3dPaintConvertSolidBckMode; art3dPaintConvertSolidBackModeCB();");
    assert_eq!(ok(&mut c, "control -q -en art3dPaintConvertSolidBckColor;"), json!(true));
}
