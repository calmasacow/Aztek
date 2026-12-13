//! Issue 1928: the toggle-visibility option box, the animated displacement updater and the Human IK state,
//! matte opacity, blind data, boundary, bullet and cluster Attribute Editor templates.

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

fn dims(t: &[Value]) -> Vec<(String, bool)> {
    t.iter().filter(|v| v["kind"] == "dim").filter_map(|v| Some((v["attr"].as_str()?.to_string(), v["on"].as_bool()?))).collect()
}

fn dim_of(t: &[Value], attr: &str) -> Option<bool> {
    dims(t).into_iter().filter(|(a, _)| a == attr).next_back().map(|(_, on)| on)
}

fn controls(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn suppressed(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter(|v| v["kind"] == "suppress").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1928.rs")).map(str::to_owned).collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 34, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source {};", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_state_pages_are_built() {
    let mut c = Core::new();
    ok(&mut c, "window ae1928Window; columnLayout ae1928Column; createNode transform -n pageNode;");
    let pages: [(&str, &str, &str); 7] = [
        ("AEHIKEffector2StateTemplate", "HIKEffector2State", "OutputEffectorState"),
        ("AEHIKFK2StateTemplate", "HIKFK2State", "OutputCharacterState"),
        ("AEHIKPinning2StateTemplate", "HIKPinning2State", "InputEffectorState"),
        ("AEHIKSK2StateTemplate", "HIKSK2State", "OutputCharacterState"),
        ("AEHIKState2EffectorTemplate", "HIKState2Effector", ""),
        ("AEHIKState2FKTemplate", "HIKState2FK", "InputCharacterState"),
        ("AEHIKState2SKTemplate", "HIKState2SK", ""),
    ];
    for (file, ty, suppressed_attr) in pages {
        ok(&mut c, &format!("source {file};"));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(!t.as_array().unwrap().is_empty(), "{file} recorded nothing");
        if !suppressed_attr.is_empty() {
            assert!(suppressed(&t).iter().any(|a| a == suppressed_attr), "{file}: {:?}", suppressed(&t));
        }
    }

    ok(&mut c, "source AEHIKPinning2StateTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "HIKPinning2State pageNode");
    assert!(controls(&t).iter().any(|a| a == "manipActive"), "{:?}", controls(&t));
}

#[test]
fn the_state_rows_carry_their_controls() {
    let mut c = Core::new();
    ok(&mut c, "window ae1928RowsWindow; columnLayout ae1928RowsColumn;");

    ok(&mut c, "source AEHIKEffector2StateTemplate; HIKEffector2StateAddControl(\"LeftHand\");");
    let t = aztek_host::script_objects::take_template();
    assert!(t.iter().any(|v| v["kind"] == "beginLayout" && v["title"] == "LeftHand"), "{t:?}");
    let attrs: Vec<String> = t.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["LeftHandGX", "LeftHandPull", "LeftHandStiffness"] {
        assert!(attrs.iter().any(|a| a == wanted), "HIKEffector2StateAddControl lacks {wanted}: {attrs:?}");
    }
    assert!(suppressed(&Value::Array(t)).iter().any(|a| a == "LeftHandReachT"));

    ok(&mut c, "source AEHIKFK2StateTemplate; HIKFK2StateAddControl(\"LeftArm\");");
    let t = aztek_host::script_objects::take_template();
    let attrs: Vec<String> = t.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["LeftArm", "LeftArmGX"] {
        assert!(attrs.iter().any(|a| a == wanted), "HIKFK2StateAddControl lacks {wanted}: {attrs:?}");
    }

    ok(&mut c, "source AEHIKSK2StateTemplate; HIKSK2StateAddControl(\"LeftArm\");");
    let attrs: Vec<String> = aztek_host::script_objects::take_template()
        .iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    assert!(attrs.iter().any(|a| a == "LeftArmGX"), "{attrs:?}");

    ok(&mut c, "source AEHIKState2SKTemplate; HIKState2SKAddControl(\"LeftArm\");");
    let attrs: Vec<String> = aztek_host::script_objects::take_template()
        .iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["LeftArm", "LeftArmT", "LeftArmR", "LeftArmS"] {
        assert!(attrs.iter().any(|a| a == wanted), "HIKState2SKAddControl lacks {wanted}: {attrs:?}");
    }

    ok(&mut c, "source AEHIKPinning2StateTemplate; HIKPinning2StateAddControl(\"LeftHand\");");
    let attrs: Vec<String> = aztek_host::script_objects::take_template()
        .iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["LeftHandPinT", "LeftHandPinR", "LeftHandPullOverride", "LeftHandResistOverride"] {
        assert!(attrs.iter().any(|a| a == wanted), "HIKPinning2StateAddControl lacks {wanted}: {attrs:?}");
    }

    ok(&mut c, "source AEHIKState2EffectorTemplate; HIKState2EffectorAddControl(\"LeftHand\");");
    let attrs: Vec<String> = aztek_host::script_objects::take_template()
        .iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    assert!(attrs.iter().any(|a| a == "LeftHandGX"), "{attrs:?}");

    ok(&mut c, "source AEHIKState2FKTemplate; HIKState2FKAddControl(\"LeftArm\");");
    let attrs: Vec<String> = aztek_host::script_objects::take_template()
        .iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    for wanted in ["LeftArm", "LeftArmGX"] {
        assert!(attrs.iter().any(|a| a == wanted), "HIKState2FKAddControl lacks {wanted}: {attrs:?}");
    }
}

#[test]
fn the_matte_opacity_row_follows_its_mode() {
    let mut c = Core::new();
    ok(&mut c, "source AEblackHoleControl; window ae1928MatteWindow; columnLayout ae1928MatteColumn;");
    ok(&mut c, "AEblackHoleControl(\"pageNode\");");
    let t = aztek_host::script_objects::take_template();
    let attrs: Vec<String> = t.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect();
    assert!(attrs.iter().any(|a| a == "matteOpacityMode"), "{attrs:?}");
    assert!(attrs.iter().any(|a| a == "matteOpacity"), "{attrs:?}");

    let mat = text(&mut c, "createNode lambert;");
    ok(&mut c, &format!("setAttr {mat}.matteOpacityMode 0; AEblackHoleDimControl(\"{mat}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "matteOpacity"), Some(true));
    ok(&mut c, &format!("setAttr {mat}.matteOpacityMode 1; AEblackHoleDimControl(\"{mat}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "matteOpacity"), Some(false));
    ok(&mut c, "AEblackHoleDimControl(\"noSuchNode\");");
    assert!(aztek_host::script_objects::take_template().is_empty());
}

#[test]
fn the_blind_data_and_boundary_pages_are_built() {
    let mut c = Core::new();
    ok(&mut c, "window ae1928BdWindow; columnLayout ae1928BdColumn; createNode transform -n pageNode;");
    ok(&mut c, "source AEblindDataTemplateTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "blindDataTemplate pageNode");
    assert!(controls(&t).iter().any(|a| a == "typeId"), "{:?}", controls(&t));
    ok(&mut c, "checkblindDataTemplateEnable(\"pageNode\");");
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "typeId"), Some(true));

    ok(&mut c, "source AEboundaryTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "boundary pageNode");
    let attrs = controls(&t);
    for wanted in ["order", "endPoint", "endPointTolerance"] {
        assert!(attrs.iter().any(|a| a == wanted), "AEboundaryTemplate lacks {wanted}: {attrs:?}");
    }
    // Aztek's boundary node carries no endpoint row, so a stand-in carries the switch.
    let boundary = text(&mut c, "createNode transform -n boundaryNode;");
    ok(&mut c, "addAttr -longName endPoint -attributeType bool -defaultValue 0 boundaryNode; addAttr -longName endPointTolerance -attributeType double boundaryNode;");
    ok(&mut c, &format!("setAttr {boundary}.endPoint 1; AEcheckEndPoint(\"{boundary}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "endPointTolerance"), Some(false));
    ok(&mut c, &format!("setAttr {boundary}.endPoint 0; AEcheckEndPoint(\"{boundary}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "endPointTolerance"), Some(true));
}

#[test]
fn the_bullet_pages_show_their_rows() {
    let mut c = Core::new();
    ok(&mut c, "window ae1928BulletWindow; columnLayout ae1928BulletColumn; createNode transform -n pageNode;");
    let pages: [(&str, &str, &[&str]); 3] = [
        ("AEbulletInitialStateTemplate", "bulletInitialState", &["defaultMass", "neverSleeps", "initiallySleeping", "collisionShapeType", "glueShapes"]),
        ("AEbulletRigidBodyConstraintShapeTemplate", "bulletRigidBodyConstraintShape", &["constraintType", "useReferenceFrame", "breakable", "linearConstraintX", "linearMotorEnabled", "linearSpringEnabledX"]),
        ("AEbulletSoftBodyShapeTemplate", "bulletSoftBodyShape", &["bendResistance", "selfCollision", "pressure", "enableShapeMatching", "collisionMargin"]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        let attrs = controls(&t);
        for attr in wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }

    // The never-sleep switch dims the initial sleeping flag.
    ok(&mut c, "source AEbulletInitialStateTemplate;");
    ok(&mut c, "createNode transform -n bodyNode; addAttr -longName neverSleeps -attributeType bool -defaultValue 0 bodyNode; addAttr -longName initiallySleeping -attributeType bool -defaultValue 0 bodyNode;");
    ok(&mut c, "callUpdateNeverSleep(\"bodyNode\");");
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "initiallySleeping"), Some(false));
    ok(&mut c, "setAttr bodyNode.neverSleeps 1; callUpdateNeverSleep(\"bodyNode\");");
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "initiallySleeping"), Some(true));

    // The Python UI updaters have no host partner but the procedures accept the call.
    ok(&mut c, "source AEbulletRigidBodyConstraintShapeTemplate; callUpdateConstraintUI(\"bodyNode\");");
    ok(&mut c, "source AEbulletSoftBodyShapeTemplate; callUpdateSoftbodyUI(\"bodyNode\");");
}

#[test]
fn the_cluster_weight_row_shows_the_weighted_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEclusterHandleWtNodeNew; window ae1928ClusterWindow; columnLayout ae1928ClusterColumn;");
    ok(&mut c, "polyCube -n weightedCube;");
    ok(&mut c, "AEclusterHandleWtNodeNew(\"weightedCube.translate\");");
    assert!(flag(&mut c, "textFieldButtonGrp -exists translateWtNode;"));
    assert_eq!(text(&mut c, "textFieldButtonGrp -q -text translateWtNode;"), "weightedCube");
    ok(&mut c, "AEclusterHandleWtNodeReplace(\"weightedCube.translate\");");
    assert_eq!(text(&mut c, "textFieldButtonGrp -q -text translateWtNode;"), "weightedCube");
}

#[test]
fn the_option_box_round_trips_its_value() {
    let mut c = Core::new();
    ok(&mut c, "source getOptionBox; source toggleVisibilityAndKeepSelectionOptions;");
    ok(&mut c, "toggleVisibilityAndKeepSelectionOptions();");
    assert!(flag(&mut c, "radioButtonGrp -exists toggleVisibilityAndKeepSelectionBehaviour;"));
    assert_eq!(int(&mut c, "optionVar -q toggleVisibilityAndKeepSelectionBehaviour;"), 1);
    assert_eq!(int(&mut c, "radioButtonGrp -q -select toggleVisibilityAndKeepSelectionBehaviour;"), 1);

    // A change in the box reaches the option variable without running the command.
    ok(&mut c, "radioButtonGrp -edit -select 2 toggleVisibilityAndKeepSelectionBehaviour;");
    ok(&mut c, "toggleVisibilityAndKeepSelectionCallback(getOptionBox(), 0);");
    assert_eq!(int(&mut c, "optionVar -q toggleVisibilityAndKeepSelectionBehaviour;"), 2);

    // Reset returns the value and the box to the factory choice.
    ok(&mut c, "radioButtonGrp -edit -select 2 toggleVisibilityAndKeepSelectionBehaviour;");
    ok(&mut c, "toggleVisibilityAndKeepSelectionSetup(getOptionBox(), 1);");
    assert_eq!(int(&mut c, "optionVar -q toggleVisibilityAndKeepSelectionBehaviour;"), 1);
    assert_eq!(int(&mut c, "radioButtonGrp -q -select toggleVisibilityAndKeepSelectionBehaviour;"), 1);

    // Apply with the command absent warns and keeps the value.
    ok(&mut c, "radioButtonGrp -edit -select 2 toggleVisibilityAndKeepSelectionBehaviour;");
    ok(&mut c, "toggleVisibilityAndKeepSelectionCallback(getOptionBox(), 1);");
    assert_eq!(int(&mut c, "optionVar -q toggleVisibilityAndKeepSelectionBehaviour;"), 2);
}

#[test]
fn the_animated_displacement_updater_guards_its_work() {
    let mut c = Core::new();
    ok(&mut c, "source updateAnimatedDisplacement;");
    // Missing names do nothing.
    ok(&mut c, "doUpdateAnimatedDisplacement(\"noNode\", \"noMesh\", \"noShader\");");
    ok(&mut c, "updateAnimatedDisplacement(\"noNode\", \"noMesh\", \"noShader\");");

    ok(&mut c, "polyCube -n animatedCube;");
    let shader = text(&mut c, "createNode displacementShader;");
    // An object with no shading engine is left alone.
    ok(&mut c, &format!("doUpdateAnimatedDisplacement(\"animatedCube\", \"animatedCubeShape\", \"{shader}\");"));
    assert!(flag(&mut c, &format!("objExists {shader};")));
    // The conversion step warns and changes nothing when the host has no displacementToPoly.
    ok(&mut c, &format!("doUpdateAnimatedDisplacementImp(\"animatedCube\", \"animatedCubeShape\", \"{shader}\", \"none.displacementShader\", {{}});"));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1928.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
