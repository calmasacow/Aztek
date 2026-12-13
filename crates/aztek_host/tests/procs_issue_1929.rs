//! Issue 1929: the connection override, curve intersect, directional light, dynamics controller and globals,
//! field distance, fractal, Human IK joint and handle, input, circle, mandelbrot, membrane, multi-input,
//! nucleus and optical FX attribute-editor pages.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn controls(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn last_titles(t: &Value) -> Vec<String> {
    t.as_array().map(|a| a.iter().filter_map(|v| v["title"].as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn dims(t: &[Value]) -> Vec<(String, bool)> {
    t.iter().filter(|v| v["kind"] == "dim").filter_map(|v| Some((v["attr"].as_str()?.to_string(), v["on"].as_bool()?))).collect()
}

fn dim_of(t: &[Value], attr: &str) -> Option<bool> {
    dims(t).into_iter().filter(|(a, _)| a == attr).next_back().map(|(_, on)| on)
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1929.rs")).map(str::to_owned).collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 33, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source {};", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_pages_load_and_record_their_rows() {
    let mut c = Core::new();
    ok(&mut c, "window ae1929Window; columnLayout ae1929Column; createNode transform -n pageNode;");
    let pages: [(&str, &str, &[&str]); 12] = [
        ("AEconnectionOverrideTemplate", "connectionOverride", &["enabled", "attribute"]),
        ("AEcurveIntersectTemplate", "curveIntersect", &["tolerance", "useDirection", "direction"]),
        ("AEdirectionalLightTemplate", "directionalLight", &["shadowColor", "useRayTraceShadows", "lightAngle"]),
        ("AEdynGlobalsTemplate", "dynGlobals", &["overSamples", "useParticleDiskCache", "cacheDirectory", "minFrameCached", "maxFrameCached"]),
        ("AEfractalTemplate", "fractal", &["amplitude", "threshold", "ratio", "frequencyRatio", "animated", "time", "timeRatio"]),
        ("AEhikFKJointTemplate", "hikFKJoint", &["look", "radius", "scaleOffset", "jointOrient", "side", "otherType", "drawLabel"]),
        ("AEhikHandleTemplate", "hikHandle", &["activate", "postureType", "expertMode", "headPull", "leftFingerBasePull", "rollExtractionMode", "neckStiffness", "leftElbowKillPitch", "leftHandThumbTip", "rightFootThumbTip"]),
        ("AEmakeNurbCircleTemplate", "makeNurbCircle", &["sweep", "radius", "degree", "useTolerance", "tolerance", "sections", "normal", "fixCenter", "center", "first"]),
        ("AEmandelbrot3DTemplate", "mandelbrot3D", &["mandelbrotType", "mandelbrotShadeMethod", "zoomFactor", "centerX", "depth", "points", "juliaU", "boxRadius", "focus", "implode"]),
        ("AEmembraneTemplate", "membrane", &["enable", "spaceScale", "gravity", "windSpeed", "collide", "selfCollide", "stretchResistance", "turbulence", "pressureMethod", "pressure", "steps"]),
        ("AEnucleusTemplate", "nucleus", &["enable", "visibility", "gravity", "windSpeed", "usePlane", "planeOrigin", "subSteps", "currentTime", "timeScale"]),
        ("AEopticalFXTemplate", "opticalFX", &["active", "lensFlare", "glowType", "glowColor", "haloColor", "flareColor", "noiseUscale"]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let node = if ty == "directionalLight" { text(&mut c, "createNode directionalLight;") } else { "pageNode".to_string() };
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} {node}"));
        assert!(!t.as_array().unwrap().is_empty(), "{file} recorded no page");
        let attrs = controls(&t);
        for attr in wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }

    // The curve intersect inputs are custom rows once AEinputNew is there.
    ok(&mut c, "source AEcurveIntersectTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "curveIntersect pageNode");
    let covered: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "custom")
        .filter_map(|v| v["attrs"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(",")))
        .collect();
    let all = covered.join(",");
    for attr in ["inputCurve1", "inputCurve2"] {
        assert!(all.contains(attr), "AEcurveIntersectTemplate lacks {attr}: {all}");
    }
}

#[test]
fn the_field_and_input_pages_are_built_directly() {
    let mut c = Core::new();
    ok(&mut c, "window ae1929FieldWindow; columnLayout ae1929FieldColumn;");
    ok(&mut c, "source AEfieldDistance; AEfieldDistance(\"pageNode\");");
    let t = aztek_host::script_objects::take_template();
    let attrs: Vec<String> = t.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["useMaxDistance", "maxDistance"] {
        assert!(attrs.iter().any(|a| a == wanted), "AEfieldDistance lacks {wanted}: {attrs:?}");
    }
    assert!(last_titles(&Value::Array(t)).iter().any(|t| t == "Distance"));

    // The controller page is a note only, through its custom row.
    ok(&mut c, "source AEdynControllerTemplate; AEdynControllerTemplate(\"controllerNode\");");
    let t = aztek_host::script_objects::take_template();
    assert!(t.iter().any(|v| v["kind"] == "custom" && v["newProc"] == "AEdynControllerMessage"), "{t:?}");
    ok(&mut c, "AEdynControllerMessage(\"controllerNode\");");
    assert!(flag(&mut c, "text -exists dynControllerText;"));
    ok(&mut c, "AEdynControllerMessage(\"controllerNode\");");
    assert!(flag(&mut c, "text -exists dynControllerText;"));
}

#[test]
fn the_callbacks_dim_the_rows_their_switches_hide() {
    let mut c = Core::new();
    ok(&mut c, "window ae1929CbWindow; columnLayout ae1929CbColumn;");

    ok(&mut c, "source AEcurveIntersectTemplate;");
    let curve = text(&mut c, "createNode curveIntersect;");
    ok(&mut c, &format!("setAttr {curve}.useDirection 0; useDirectionControls(\"{curve}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "direction"), Some(true));
    ok(&mut c, &format!("setAttr {curve}.useDirection 1; useDirectionControls(\"{curve}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "direction"), Some(false));

    ok(&mut c, "source AEdirectionalLightTemplate;");
    let light = text(&mut c, "createNode directionalLight;");
    ok(&mut c, &format!("setAttr {light}.useRayTraceShadows 0; checkUseRayTraceShadows2(\"{light}\");"));
    let t = aztek_host::script_objects::take_template();
    for attr in ["lightAngle", "shadowRays", "rayDepthLimit"] {
        assert_eq!(dim_of(&t, attr), Some(true), "{attr}");
    }
    ok(&mut c, &format!("setAttr {light}.useRayTraceShadows 1; checkUseRayTraceShadows2(\"{light}\");"));
    let t = aztek_host::script_objects::take_template();
    for attr in ["lightAngle", "shadowRays", "rayDepthLimit"] {
        assert_eq!(dim_of(&t, attr), Some(false), "{attr}");
    }

    ok(&mut c, "source AEmakeNurbCircleTemplate;");
    let circle = text(&mut c, "createNode makeNurbCircle;");
    ok(&mut c, &format!("setAttr {circle}.useTolerance 0; circleUseTolControls(\"{circle}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "tolerance"), Some(true));
    assert_eq!(dim_of(&t, "sections"), Some(false));
    ok(&mut c, &format!("setAttr {circle}.useTolerance 1; circleUseTolControls(\"{circle}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "tolerance"), Some(false));
    assert_eq!(dim_of(&t, "sections"), Some(true));

    ok(&mut c, "source AEfractalTemplate;");
    let fractal = text(&mut c, "createNode fractal;");
    ok(&mut c, &format!("setAttr {fractal}.animated 0; checkAnimated(\"{fractal}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "time"), Some(true));
    assert_eq!(dim_of(&t, "timeRatio"), Some(true));
    ok(&mut c, &format!("setAttr {fractal}.animated 1; checkAnimated(\"{fractal}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "time"), Some(false));
    assert_eq!(dim_of(&t, "timeRatio"), Some(false));

    ok(&mut c, "source AEnucleusTemplate;");
    let nucleus = text(&mut c, "createNode nucleus;");
    ok(&mut c, &format!("setAttr {nucleus}.usePlane 0; AEnucleusUpdateUsePlane(\"{nucleus}\");"));
    let t = aztek_host::script_objects::take_template();
    for attr in ["planeOrigin", "planeNormal", "planeBounce", "planeFriction", "planeStickiness"] {
        assert_eq!(dim_of(&t, attr), Some(true), "{attr}");
    }
    ok(&mut c, &format!("setAttr {nucleus}.usePlane 1; AEnucleusUpdateUsePlane(\"{nucleus}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "planeOrigin"), Some(false));
}

#[test]
fn the_connection_override_locks_its_attribute_row_once_it_has_a_value() {
    let mut c = Core::new();
    ok(&mut c, "source AEconnectionOverrideTemplate;");
    ok(&mut c, "createNode transform -n overrideNode;");
    ok(&mut c, "AEconnectionOverrideAttrChanged(\"overrideNode\");");
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "attribute"), Some(false));
    ok(&mut c, "addAttr -longName attrValue -attributeType double overrideNode;");
    ok(&mut c, "AEconnectionOverrideAttrChanged(\"overrideNode\");");
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "attribute"), Some(true));
}

#[test]
fn the_callbacks_leave_a_missing_node_alone() {
    let mut c = Core::new();
    for src in [
        "source AEcurveIntersectTemplate; useDirectionControls(\"nope\");",
        "source AEdirectionalLightTemplate; checkUseRayTraceShadows2(\"nope\");",
        "source AEmakeNurbCircleTemplate; circleUseTolControls(\"nope\");",
        "source AEfractalTemplate; checkAnimated(\"nope\");",
        "source AEnucleusTemplate; AEnucleusUpdateUsePlane(\"nope\");",
        "source AEmembraneTemplate; AEmembraneUpdatePressure(\"nope\");",
        "source AEopticalFXTemplate; checkLensFlare(\"nope\");",
        "source AEfieldDistance; checkFieldUseMaxDistance(\"nope\");",
        "source AEhikHandleTemplate; AEhikExpertModeEnable(\"nope\");",
        "source AEhikFKJointTemplate; updatehikFKJointTRSOffsetControls(\"nope\");",
    ] {
        ok(&mut c, src);
        assert!(aztek_host::script_objects::take_template().is_empty(), "{src}");
    }
}

#[test]
fn the_expert_mode_dims_the_pull_and_stiffness_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AEhikHandleTemplate;");
    // Aztek has no hikHandle node, so a stand-in carries the switch and the rows.
    ok(&mut c, "createNode transform -n handleNode; addAttr -longName expertMode -attributeType bool -defaultValue 0 handleNode;");
    ok(&mut c, "AEhikExpertModeEnable(\"handleNode\");");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "headPull"), Some(true));
    assert_eq!(dim_of(&t, "leftKneeMaxExtension"), Some(true));
    assert!(dims(&t).iter().all(|(_, on)| *on), "every expert row is dimmed when expert mode is off");
    ok(&mut c, "setAttr handleNode.expertMode 1; AEhikExpertModeEnable(\"handleNode\");");
    let t = aztek_host::script_objects::take_template();
    assert!(dims(&t).iter().all(|(_, on)| !*on), "every expert row is live in expert mode");
}

#[test]
fn the_single_input_row_shows_the_connected_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEinputNew; window ae1929InputWindow; columnLayout ae1929InputColumn;");
    ok(&mut c, "circle -n inputCircle -radius 1;");
    let info = text(&mut c, "createNode curveInfo;");
    let input = format!("{info}.inputCurve");
    ok(&mut c, &format!("AEinputNew(\"Input Curve\", \"{input}\");"));
    assert!(flag(&mut c, "textField -exists inputConnected;"));
    assert!(!flag(&mut c, "control -q -enable goToConnectedInput;"));
    ok(&mut c, "connectAttr inputCircleShape.worldSpace[0] curveInfo1.inputCurve;");
    ok(&mut c, &format!("AEinputReplace(\"Input Curve\", \"{input}\");"));
    assert_eq!(text(&mut c, "textField -q -text inputConnected;"), "inputCircleShape");
    assert!(flag(&mut c, "control -q -enable goToConnectedInput;"));
}

#[test]
fn the_multi_input_rows_follow_the_connections() {
    let mut c = Core::new();
    ok(&mut c, "source AEmultiInputNew; window ae1929MultiWindow; columnLayout ae1929MultiColumn;");
    ok(&mut c, "createNode transform -n multiHolder; circle -n multiCurve -radius 1;");
    let info = text(&mut c, "createNode curveInfo;");
    let input = format!("{info}.inputCurve");
    ok(&mut c, &format!("AEmultiInputNew(\"Input Curve\", \"{input}\");"));
    // A curveInfo's input takes one connection; the row count follows the connections.
    assert!(flag(&mut c, "columnLayout -exists inputCurveColumn;"));
    assert!(!flag(&mut c, "rowLayout -exists row0;"));
    ok(&mut c, &format!("connectAttr multiCurveShape.worldSpace[0] {input};"));
    ok(&mut c, &format!("AEmultiInputReplace(\"Input Curve\", \"{input}\");"));
    assert!(flag(&mut c, "rowLayout -exists row0;"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve0;"), "multiCurveShape");
}

#[test]
fn the_multi_input_popup_follows_the_connection() {
    let mut c = Core::new();
    ok(&mut c, "source AEmultiInputNew; window ae1929MultiPopupWindow; columnLayout ae1929MultiPopupColumn;");
    ok(&mut c, "circle -n multiCurve -radius 1;");
    let info = text(&mut c, "createNode curveInfo;");
    let input = format!("{info}.inputCurve");
    ok(&mut c, &format!("connectAttr multiCurveShape.worldSpace[0] {input};"));
    ok(&mut c, &format!("AEmultiInputNew(\"Input Curve\", \"{input}\");"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve0;"), "multiCurveShape");
    assert_eq!(text(&mut c, "menuItem -q -label goToConnectedMenuItem;"), "multiCurveShape");
    assert_eq!(text(&mut c, "menuItem -q -command goToConnectedMenuItem;"), "showEditor multiCurveShape");

    // Another curve takes over the same input: every part of the row names it after the replace.
    ok(&mut c, "circle -n replacement -radius 2;");
    ok(&mut c, &format!("connectAttr -force replacementShape.worldSpace[0] {input};"));
    ok(&mut c, &format!("AEmultiInputReplace(\"Input Curve\", \"{input}\");"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve0;"), "replacementShape");
    assert_eq!(text(&mut c, "menuItem -q -label goToConnectedMenuItem;"), "replacementShape");
    assert_eq!(text(&mut c, "menuItem -q -command goToConnectedMenuItem;"), "showEditor replacementShape");
}

#[test]
fn the_multi_input_rows_a_replace_makes_get_a_popup() {
    let mut c = Core::new();
    ok(&mut c, "source AEmultiInputNew; window ae1929MultiRowWindow; columnLayout ae1929MultiRowColumn;");
    ok(&mut c, "circle -n firstCurve -radius 1;");
    let loft = text(&mut c, "createNode loft;");
    let input = format!("{loft}.inputCurve");
    ok(&mut c, &format!("connectAttr firstCurveShape.worldSpace[0] {input}[0];"));
    ok(&mut c, &format!("AEmultiInputNew(\"Input Curve\", \"{input}\");"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve0;"), "firstCurveShape");
    // A second curve adds a row, and a replace is what makes it: its arrow has a popup of its own.
    ok(&mut c, "circle -n secondCurve -radius 2;");
    ok(&mut c, &format!("connectAttr secondCurveShape.worldSpace[0] {input}[1];"));
    ok(&mut c, &format!("AEmultiInputReplace(\"Input Curve\", \"{input}\");"));
    assert!(flag(&mut c, "rowLayout -exists row1;"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve1;"), "secondCurveShape");
    assert_eq!(int(&mut c, "rowLayout -q -numberOfPopupMenus row1;"), 1);
    assert_eq!(text(&mut c, "menuItem -q -label goToConnectedMenuItem;"), "secondCurveShape");
    assert_eq!(text(&mut c, "menuItem -q -command goToConnectedMenuItem;"), "showEditor secondCurveShape");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1929.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
