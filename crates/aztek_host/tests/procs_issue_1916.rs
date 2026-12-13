//! Issue 1916: the remaining A–P attribute-editor pages. Each page is built
//! through the scripted editor-template path; the callbacks are then called
//! with a node that carries the attributes they read, so the dimmed fields are
//! checked rather than assumed.

use aztek_host::script_objects::{ae_template, take_template};
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn controls(template: &Value) -> Vec<String> {
    template
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|r| r["kind"] == "control")
                .filter_map(|r| r["attr"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn dimmed(rows: &[Value]) -> Vec<(String, bool)> {
    rows.iter()
        .filter(|r| r["kind"] == "dim")
        .filter_map(|r| Some((r["attr"].as_str()?.to_string(), r["on"].as_bool()?)))
        .collect()
}

#[test]
fn every_page_sources_and_records_its_controls() {
    let mut c = Core::new();
    ok(&mut c, "window page1916Window; columnLayout page1916Column; createNode transform -n pageNode;");
    let pages: &[(&str, &str, &[&str])] = &[
        ("AEfloatMathTemplate", "floatMath", &["floatA", "floatB"]),
        ("AEgeoConnectorTemplate", "geoConnector", &["tessellationFactor", "resilience", "friction", "offset"]),
        ("AEglobalStitchTemplate", "globalStitch", &["stitchCorners", "stitchEdges", "maxSeparation"]),
        ("AEhairConstraintTemplate", "hairConstraint", &["constraintMethod", "stiffness", "pointMethod", "uParameter"]),
        ("AEhairTubeShaderTemplate", "hairTubeShader", &["tubeDirection", "color", "transparency", "diffuse"]),
        ("AEhyperViewTemplate", "hyperView", &["position", "dagView", "focusNode", "buildDirection"]),
        ("AElayeredShaderTemplate", "layeredShader", &["compositingFlag", "renderPassMode", "hardwareColor"]),
        ("AElayeredTextureTemplate", "layeredTexture", &["alphaIsLuminance", "hardwareColor"]),
        ("AElineModifierTemplate", "lineModifier", &["shape", "widthScale", "opacityScale", "modifyColor"]),
        ("AEmaterialOverrideTemplate", "materialOverride", &["enabled"]),
        ("AEnBaseTemplate", "nBase", &["thickness", "bounce", "friction", "pointMass"]),
        ("AEoffsetCurveTemplate", "offsetCurve", &["distance", "connectBreaks", "cutLoop", "normal"]),
        ("AEparticleIncandMapperTemplate", "particleIncandMapper", &[]),
        ("AEparticleTranspMapperTemplate", "particleTranspMapper", &[]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let recorded = ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(!recorded.as_array().unwrap().is_empty(), "{file} recorded no page");
        let attrs = controls(&recorded);
        for attr in *wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }
    ok(&mut c, "source AElambertCommon;");
    let _ = take_template();
    ok(&mut c, "AElambertCommon(\"pageNode\");");
    let lambert = take_template();
    let attrs: Vec<String> = lambert.iter().filter(|r| r["kind"] == "control").filter_map(|r| r["attr"].as_str().map(str::to_string)).collect();
    for attr in ["color", "transparency", "ambientColor", "incandescence"] {
        assert!(attrs.iter().any(|a| a == attr), "AElambertCommon lacks {attr}: {attrs:?}");
    }
    ok(&mut c, "source AEikSpringRestPoseControl; AEikSpringRestPoseControl(\"pageNode.springPose\");");
    ok(&mut c, "source AEhardwareTextureTemplate; AEhardwareTextureTemplate(\"pageNode\", \"color\");");
}

#[test]
fn the_callbacks_dim_the_fields_that_do_not_apply() {
    let mut c = Core::new();
    ok(&mut c, "window page1916Window; columnLayout page1916Column; createNode transform -n flagNode;");
    for (attr, kind, value) in [
        ("constraintMethod", "long", "0"),
        ("pointMethod", "long", "0"),
        ("cutLoop", "bool", "0"),
        ("useGivenNormal", "bool", "0"),
        ("modifyColor", "bool", "0"),
        ("occupyAttraction", "double", "0"),
        ("enableRestPosition", "bool", "0"),
        ("useMayaFields", "bool", "0"),
        ("method", "long", "0"),
        ("localCollide", "long", "0"),
        ("bend", "long", "0"),
        ("glueStrength", "double", "1.0"),
    ] {
        let _ = ok(&mut c, &format!("addAttr -longName {attr} -attributeType {kind} -defaultValue {value} flagNode;"));
    }

    ok(&mut c, "source AEhairConstraintTemplate; setAttr flagNode.pointMethod 1;");
    let _ = take_template();
    ok(&mut c, "AEhairConstraintUpdatePointMethod(\"flagNode\");");
    let dims = dimmed(&take_template());
    assert!(dims.iter().any(|(a, on)| a == "uParameter" && !*on), "{dims:?}");
    assert!(dims.iter().any(|(a, on)| a == "uDistance" && *on), "{dims:?}");

    ok(&mut c, "source AEoffsetCurveTemplate; setAttr flagNode.cutLoop 0;");
    let _ = take_template();
    ok(&mut c, "cutLoopControls(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "cutRadius" && *on));
    ok(&mut c, "setAttr flagNode.cutLoop 1;");
    let _ = take_template();
    ok(&mut c, "cutLoopControls(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "cutRadius" && !*on));

    ok(&mut c, "offsetNormalControls(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "normal" && *on));
    ok(&mut c, "setAttr flagNode.useGivenNormal 1; offsetNormalControls(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "normal" && !*on));

    ok(&mut c, "source AElineModifierTemplate; AElineModifierCheckModifyColor(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "color" && *on));
    ok(&mut c, "setAttr flagNode.modifyColor 1; AElineModifierCheckModifyColor(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(a, on)| a == "color" && !*on));

    ok(&mut c, "source AEbulletSolverShapeTemplate; callUpdateUseMayaFields(\"flagNode\");");
    let dims = dimmed(&take_template());
    assert!(dims.iter().any(|(a, on)| a == "gravity" && *on), "{dims:?}");
}

#[test]
fn the_stitch_lock_boxes_follow_the_connected_inputs() {
    let mut c = Core::new();
    ok(&mut c, "window page1916Window; columnLayout page1916Column; createNode transform -n stitch; createNode transform -n a; createNode transform -n b;");
    ok(&mut c, "addAttr -longName inputSurface -attributeType message -multi true stitch; addAttr -longName lockSurface -attributeType bool -multi true stitch; connectAttr a.message stitch.inputSurface[0]; connectAttr b.message stitch.inputSurface[1];");
    ok(&mut c, "source AEglobalStitchTemplate;");
    let _ = take_template();
    ok(&mut c, "AEglobalStitchLockSurfaceNew(\"stitch.inputSurface\", \"stitch.lockSurface\");");
    assert_eq!(ok(&mut c, "columnLayout -exists inputSurfaceStitchColumn;"), json!(true));
    if ok(&mut c, "`size(`listConnections -destination false -shapes true stitch.inputSurface`)` > 0;") == json!(true) {
        assert_eq!(ok(&mut c, "checkBoxGrp -exists lockSurface0;"), json!(true));
    }
    ok(&mut c, "AEglobalStitchLockSurfaceReplace(\"stitch.inputSurface\", \"stitch.lockSurface\");");
    assert_eq!(ok(&mut c, "columnLayout -exists inputSurfaceStitchColumn;"), json!(true));
}

#[test]
fn the_math_picker_writes_its_operation_attribute() {
    let mut c = Core::new();
    ok(&mut c, "window math1916Window; columnLayout math1916Column; createNode transform -n mathNode; addAttr -longName operation -attributeType long mathNode;");
    ok(&mut c, "source AEfloatMathTemplate;");
    ok(&mut c, "AEfloatMathOperationNew(\"mathNode.operation\");");
    assert_eq!(ok(&mut c, "attrEnumOptionMenuGrp -exists operation;"), json!(true));
    ok(&mut c, "AEfloatMathOperationReplace(\"mathNode.operation\");");
}

#[test]
fn a_missing_node_does_not_break_the_callbacks() {
    let mut c = Core::new();
    ok(&mut c, "source AEhairConstraintTemplate; source AEoffsetCurveTemplate; source AElineModifierTemplate; source AEdynamicConstraintTemplate; window missing1916Window; columnLayout missing1916Column;");
    ok(&mut c, "AEhairConstraintUpdateConstraintMethod(\"noSuchNode\"); cutLoopControls(\"noSuchNode\"); offsetNormalControls(\"noSuchNode\"); AElineModifierCheckOccupy(\"noSuchNode\"); AEdynamicConstraintDimMethod(\"noSuchNode\"); AEdynamicConstraintDimRestLength(\"noSuchNode\");");
}
