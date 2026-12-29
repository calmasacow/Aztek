//! The Pose Editor's procedures over the poseInterpolator command.
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn poses_are_added_renamed_and_deleted_through_the_procedures() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n leftArm -p 0 0 0; joint -n leftHand -p 4 0 0; polyCube -n body -w 8 -sx 8; skinCluster leftArm leftHand body;");
    ok(&mut c, "select leftHand; createPoseInterpolator; select body;");
    let t = "leftHand_poseInterpolator";
    ok(&mut c, "string $b[] = `blendShape -frontOfChain -n fix body`;");
    ok(&mut c, "rotate 0 0 60 leftHand;");
    assert_eq!(ok(&mut c, &format!("poseInterpolatorAddShapePose {t} \"bend\" \"swing\" {{\"fix\"}} 1;")), json!(3));
    assert_eq!(ok(&mut c, "sculptTarget -q -target fix;"), json!(0));
    ok(&mut c, "sculptTarget -e -target -1 fix;");
    assert_eq!(ok(&mut c, &format!("poseInterpolatorConnectedShapeDeformers {t};")), json!(["fix"]));
    assert_eq!(ok(&mut c, &format!("poseInterpolatorPoseName {t} 3;")), json!("bend"));
    assert_eq!(ok(&mut c, &format!("poseInterpolatorPoseIndex {t} \"none\";")), json!(-1));
    ok(&mut c, "rotate 0 0 0 leftHand;");
    // Picked in the Pose Editor.
    ok(&mut c, &format!("optionVar -sv poseEditorPISelected {t} -sv poseEditorPosesSelected \"{t}.3\";"));
    assert_eq!(ok(&mut c, "getPoseEditorTreeviewSelection(2);"), json!([format!("{t}.3")]));
    ok(&mut c, &format!("poseInterpolatorGoToPose {t} \"3\";"));
    let z = ok(&mut c, "getAttr leftHand.rotateZ;").as_f64().unwrap();
    assert!((z - 60.0).abs() < 1e-3, "{z}");
    ok(&mut c, &format!("poseInterpolatorRenamePose {t} \"bend\" \"bent\";"));
    assert_eq!(ok(&mut c, "performPoseUpdate(2);").as_str().map(|x| x.starts_with(&format!("poseInterpolatorUpdatePose {t} bent"))), Some(true));
    ok(&mut c, &format!("poseInterpolatorDeletePose {t} \"3\";"));
    assert_eq!(ok(&mut c, &format!("size(`poseInterpolatorPoseNames {t}`);")), json!(3));
    ok(&mut c, &format!("deletePoseInterpolatorNode {t};"));
    assert_eq!(ok(&mut c, &format!("objExists {t};")), json!(false));
    ok(&mut c, "optionVar -remove poseEditorPISelected -remove poseEditorPosesSelected;");
}
