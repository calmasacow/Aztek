//! Attribute Editor controls, callbacks, related tabs and the soft modification picker.

use aztek_host::script_objects::{ae_template, take_template};
use aztek_host::Core;
use serde_json::{json, Value};

fn load_pages(c: &mut Core) {
    for file in [
        "AEpolyPipeTemplate", "AEpolySmoothFaceTemplate", "AEpolySmoothProxyTemplate", "AEpolySplitRingTemplate",
        "AEpolySplitTemplate", "AEpolySubdFaceTemplate", "AEprojectCurveTemplate", "AEquatNodesCommonTemplate",
        "AErevolveTemplate", "AErevolvedPrimitiveCommon", "AErigidBodyTemplate", "AEscaleConstraintTemplate",
        "AEsolidFractalTemplate", "AEtextureDeformerTemplate",
    ] {
        mel(c, &format!("source {file};"));
    }
}

fn mel(c: &mut Core, command: &str) -> Value {
    c.mel_checked(command).unwrap_or_else(|e| panic!("{command}: {e}"))
}

#[test]
fn shared_quaternion_pages_keep_the_layout_and_extra_controls() {
    let mut c = Core::new();
    mel(&mut c, "source AEquatNodesCommonTemplate; source AEquatAddTemplate; source AEquatNormalizeTemplate; polyCube -n pageNode;");
    for ty in ["quatAdd", "quatNormalize"] {
        let rows = ae_template(&mut c, &format!("{ty} pageNode"));
        let items = rows.as_array().unwrap();
        assert!(items.iter().any(|r| r["kind"] == "beginLayout" && r["title"] == "Input and Output"), "{ty}: {rows}");
        assert!(items.iter().any(|r| r["kind"] == "extraControls"), "{ty}: {rows}");
    }
}

#[test]
fn related_tab_limit_has_a_floor_only_when_configured() {
    let mut c = Core::new();
    mel(&mut c, "source AEtransformRelated; createNode transform -n tabGroup;");
    mel(&mut c, r#"global proc string[] AEmeshRelated(string $shape) { return {$shape}; }"#);
    for i in 0..10 {
        mel(&mut c, &format!("createNode mesh -n tabShape{i} -p tabGroup;"));
    }
    mel(&mut c, "optionVar -iv AEmaxRelatedTabs 5;");
    let tabs = mel(&mut c, "AEtransformRelated tabGroup;");
    assert_eq!(tabs.as_array().unwrap().last(), Some(&json!("tabGroup")), "{tabs}");

    mel(&mut c, "createNode mesh -n tabShape10 -p tabGroup;");
    let limited = mel(&mut c, "AEtransformRelated tabGroup;");
    assert_eq!(limited.as_array().unwrap().len(), 11, "{limited}");

    mel(&mut c, "optionVar -remove AEmaxRelatedTabs;");
    let unlimited = mel(&mut c, "AEtransformRelated tabGroup;");
    assert_eq!(unlimited.as_array().unwrap().last(), Some(&json!("tabGroup")), "{unlimited}");
}

#[test]
fn pages_expose_their_controls_and_callbacks() {
    let mut c = Core::new();
    load_pages(&mut c);
    mel(&mut c, "window aeWindow; columnLayout aeBody; createNode transform -n panelNode;");
    for (ty, driver, callback, field) in [
        ("polyPipe", "roundCap", "AEpolyPipeEnableRoundCap", "radius"),
        ("polySmoothFace", "method", "polySmoothFaceControls", "divisions"),
        ("polySmoothProxy", "method", "polySmoothProxyControls", "linearLevel"),
        ("polySplitRing", "splitType", "AEupdatePolySplitRingTemplateValues", "weight"),
        ("polySplit", "insertWithEdgeFlow", "polySplitControls", "smoothingAngle"),
        ("polySubdFace", "subdMethod", "checkSubdTemplateEnable", "divisionsU"),
        ("projectCurve", "useNormal", "AEcheckUseNormal", "direction"),
        ("revolve", "useTolerance", "checkRevolveUseTolerance", "sections"),
        ("rigidBody", "active", "activeControls", "mass"),
        ("scaleConstraint", "enableRestPosition", "AEenableRestScaleCallback", "restScale"),
        ("solidFractal", "animated", "AEsolidFractalCheckAnimated", "timeRatio"),
        ("textureDeformer", "direction", "switchTextureDeformerVectorModeUI", "vectorOffset"),
    ] {
        mel(&mut c, &format!("AE{ty}Template panelNode;"));
        let rows = ae_template(&mut c, &format!("{ty} panelNode"));
        let items = rows.as_array().unwrap();
        assert!(items.iter().any(|r| r["attr"] == driver && r["changeCommand"] == callback), "{ty}: {rows}");
        assert!(items.iter().any(|r| r["kind"] == "control" && r["attr"] == field), "{ty}: {rows}");
    }
    for (call, field) in [
        ("AErevolvedPrimitiveCommon panelNode", "heightRatio"),
        ("quatBinaryTemplate", "input2Quat"),
        ("quatUnaryTemplate", "inputQuat"),
    ] {
        take_template();
        mel(&mut c, &format!("{call};"));
        assert!(take_template().iter().any(|r| r["attr"] == field), "{call}");
    }
}

#[test]
fn callbacks_follow_attribute_changes() {
    let mut c = Core::new();
    load_pages(&mut c);
    mel(&mut c, "createNode transform -n flags;");
    for attr in ["roundCap", "method", "smoothUVs", "splitType", "enableProfileCurve", "insertWithEdgeFlow",
                 "subdMethod", "useNormal", "useTolerance", "active", "enableRestPosition", "animated", "direction"] {
        mel(&mut c, &format!("addAttr -ln {attr} -at long -dv 0 flags;"));
    }
    for (callback, driver, value, field, initial) in [
        ("AEpolyPipeEnableRoundCap", "roundCap", 1, "roundCapHeightCompensation", true),
        ("polySmoothFaceControls", "method", 1, "subdivisionLevels", true),
        ("polySmoothProxyControls", "method", 1, "exponentialLevel", false),
        ("polySmoothFaceControls", "smoothUVs", 1, "keepMapBorders", true),
        ("AEupdatePolySplitRingTemplateValues", "splitType", 2, "divisions", true),
        ("AEupdatePolySplitRingTemplateValues", "enableProfileCurve", 1, "profileCurve", true),
        ("polySplitControls", "insertWithEdgeFlow", 1, "adjustEdgeFlow", true),
        ("checkSubdTemplateEnable", "subdMethod", 1, "divisionsU", true),
        ("AEcheckUseNormal", "useNormal", 1, "direction", false),
        ("checkRevolveUseTolerance", "useTolerance", 1, "sections", false),
        ("revPrimUseTolControls", "useTolerance", 1, "spans", false),
        ("activeControls", "active", 1, "mass", true),
        ("AEenableRestScaleCallback", "enableRestPosition", 1, "restScale", true),
        ("AEsolidFractalCheckAnimated", "animated", 1, "timeRatio", true),
        ("switchTextureDeformerVectorModeUI", "direction", 2, "vectorStrength", true),
    ] {
        for (v, expected) in [(0, initial), (value, !initial)] {
            take_template();
            mel(&mut c, &format!("setAttr flags.{driver} {v}; {callback} flags;"));
            let rows = take_template();
            let dim = rows.iter().rev().find(|r| r["kind"] == "dim" && r["attr"] == field);
            assert_eq!(dim.map(|r| &r["on"]), Some(&json!(expected)), "{callback} {field} {v}: {rows:?}");
        }
        mel(&mut c, &format!("setAttr flags.{driver} 0;"));
    }
}

#[test]
fn related_nodes_compare_paths_and_end_with_the_preferred_tab() {
    let mut c = Core::new();
    mel(&mut c, "source AEtransformRelated; createNode transform -n parentTab; createNode transform -n childTab -p parentTab;");
    assert_eq!(mel(&mut c, r#"AEisLastNodeDuplicated({"", "childTab", "|parentTab|childTab"});"#), json!(1));
    assert_eq!(mel(&mut c, r#"AEisLastNodeDuplicated({"childTab", "parentTab"});"#), json!(0));
    assert_eq!(mel(&mut c, "AEtransformRelated childTab;"), json!(["childTab"]));
    mel(&mut c, "polyCube -n tabBox;");
    let tabs = mel(&mut c, "AEtransformRelated tabBox;");
    let names = tabs.as_array().unwrap();
    assert!(names[0].as_str().unwrap().ends_with("|tabBoxShape"), "{tabs}");
    assert!(names.len() > 1, "{tabs}");
    mel(&mut c, r#"global proc string[] AEmeshRelated(string $shape) { return {$shape, "childTab", "childTab"}; }"#);
    let chosen = mel(&mut c, "AEtransformRelated tabBox;");
    assert_eq!(chosen.as_array().unwrap().last(), Some(&json!("childTab")), "{chosen}");
}

#[test]
fn weighted_node_picker_refreshes_for_the_next_handle() {
    let mut c = Core::new();
    mel(&mut c, "window picker; columnLayout pickerBody; createNode transform -n driver;");
    for name in ["first", "second"] {
        mel(&mut c, &format!("createNode transform -n {name}; addAttr -ln weighted -at message {name};"));
    }
    mel(&mut c, "connectAttr driver.message first.weighted; AEsoftModHandleWtNodeNew first.weighted;");
    assert_eq!(mel(&mut c, "textFieldButtonGrp -q -tx weightedWtNode;"), json!("driver"));
    mel(&mut c, "AEsoftModHandleWtNodeReplace second.weighted;");
    assert_eq!(mel(&mut c, "textFieldButtonGrp -q -tx weightedWtNode;"), json!("second"));
}

#[test]
fn picker_assigns_a_weighted_transform() {
    let mut c = Core::new();
    mel(&mut c, "window picker; columnLayout body; createNode transform -n elbow; polyCube -n sleeve; softMod sleeve;");
    mel(&mut c, "AEsoftModHandleWtNodeNew softMod1Handle.weightedNode;");
    let edit = mel(&mut c, "textFieldButtonGrp -q -changeCommand weightedNodeWtNode;");
    mel(&mut c, "textFieldButtonGrp -e -text elbow weightedNodeWtNode;");
    mel(&mut c, edit.as_str().expect("driver edit callback"));
    assert_eq!(mel(&mut c, "softMod -q -weightedNode softMod1;"), json!(["elbow", "elbow"]));
    mel(&mut c, "textFieldButtonGrp -e -text nonexistent weightedNodeWtNode;");
    mel(&mut c, edit.as_str().unwrap());
    assert_eq!(mel(&mut c, "textFieldButtonGrp -q -text weightedNodeWtNode;"), json!("elbow"));
}
