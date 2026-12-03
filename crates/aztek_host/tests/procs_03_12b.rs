//! Skeleton and Skin perform procedures with their option boxes: performSetPrefAngle and performAssumePrefAngle over
//! prefAngleTabBasic, performAddInfluence and doAddInfluenceArgList, performRemoveInfluence and
//! doRemoveInfluenceArgList, and performMaxInfluences.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(v: serde_json::Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn preferred_angle_procedures() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove prefAngleHierarchy;");
    assert_eq!(ok(&mut c, "performSetPrefAngle 2;"), json!("joint -edit -setPreferredAngles -children"));
    assert_eq!(ok(&mut c, "performAssumePrefAngle 2;"), json!("joint -edit -assumePreferredAngles -children"));

    ok(&mut c, "select -cl; joint -n paA -p 0 0 0; joint -n paB -p 0 2 0; select -cl;");
    ok(&mut c, "rotate 0 0 20 paA; rotate 0 0 10 paB; select -r paA; performSetPrefAngle 0;");
    assert!((num(ok(&mut c, "getAttr paB.preferredAngleZ;")) - 10.0).abs() < 1e-6);
    ok(&mut c, "rotate 0 0 0 paA; rotate 0 0 0 paB; select -r paA; performAssumePrefAngle 0;");
    assert!((num(ok(&mut c, "getAttr paA.rz;")) - 20.0).abs() < 1e-6);
    assert!((num(ok(&mut c, "getAttr paB.rz;")) - 10.0).abs() < 1e-6);

    // Selected joints only: the joint below keeps its rotation.
    ok(&mut c, "performSetPrefAngle 1; radioButtonGrp -e -sl 1 prefAngleSpan; prefAngleSetCallback prefAngleBasicLayout 0;");
    assert_eq!(ok(&mut c, "performAssumePrefAngle 2;"), json!("joint -edit -assumePreferredAngles"));
    ok(&mut c, "rotate 0 0 0 paA; rotate 0 0 0 paB; select -r paA; performAssumePrefAngle 0;");
    assert!((num(ok(&mut c, "getAttr paA.rz;")) - 20.0).abs() < 1e-6);
    assert!(num(ok(&mut c, "getAttr paB.rz;")).abs() < 1e-6);
    ok(&mut c, "prefAngleSetup prefAngleBasicLayout 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl prefAngleSpan;"), json!(2));
    ok(&mut c, "optionVar -remove prefAngleHierarchy;");
    assert!(c.mel_checked("select -cl; performSetPrefAngle 0;").is_err());
}

const ADD_VARS: &[&str] = &[
    "addInfluenceUseGeometry", "addInfluenceDropoff", "addInfluencePolySmoothness", "addInfluenceNurbsSamples",
    "addInfluenceLockWeights", "addInfluenceDefaultWeight",
];

#[test]
fn influence_procedures() {
    let mut c = Core::new();
    for v in ADD_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "optionVar -remove maxInfluencesCount;");
    assert_eq!(ok(&mut c, "performAddInfluence 2;"), json!("doAddInfluenceArgList 1 { \"0\",\"4\",\"0\",\"10\",\"0\",\"0\" }"));
    assert_eq!(ok(&mut c, "performRemoveInfluence 2;"), json!("doRemoveInfluenceArgList 1 { }"));
    assert_eq!(ok(&mut c, "performMaxInfluences 2;"), json!("skinCluster -edit -maximumInfluences 5 -obeyMaxInfluences true"));

    ok(&mut c, "select -cl; joint -n inA -p 0 0 0; joint -n inB -p 0 2 0; select -cl; joint -n inC -p 1 1 0; select -cl;");
    ok(&mut c, "polyCylinder -n inGeo -h 2; move 0 1 0 inGeo; skinCluster -n inSkin inA inB inGeo;");
    ok(&mut c, "select -r inGeo inC; performAddInfluence 0;");
    assert_eq!(ok(&mut c, "size(`skinCluster -q -inf inSkin`);"), json!(3));
    ok(&mut c, "select -r inGeo inC; performRemoveInfluence 0;");
    assert_eq!(ok(&mut c, "size(`skinCluster -q -inf inSkin`);"), json!(2));

    // Locked weights from the option box.
    ok(&mut c, "performAddInfluence 1; checkBoxGrp -e -v1 1 addInfluenceLockBox; addInfluenceCallback addInfluenceOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performAddInfluence 2;"), json!("doAddInfluenceArgList 1 { \"0\",\"4\",\"0\",\"10\",\"1\",\"0\" }"));
    ok(&mut c, "select -r inGeo inC; performAddInfluence 0;");
    assert_eq!(ok(&mut c, "skinCluster -inf inC -q -lw inSkin;"), json!(true));
    for v in ADD_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }

    ok(&mut c, "performMaxInfluences 1; intSliderGrp -e -v 2 maxInfluencesSlider; maxInfluencesCallback maxInfluencesOptionsLayout 0;");
    ok(&mut c, "select -r inGeo; performMaxInfluences 0;");
    assert_eq!(ok(&mut c, "skinCluster -q -mi inSkin;"), json!(2));
    assert_eq!(ok(&mut c, "skinCluster -q -omi inSkin;"), json!(true));
    ok(&mut c, "optionVar -remove maxInfluencesCount;");
}

const SNAP_VARS: &[&str] = &["snapshotTimeRange", "snapshotStartTime", "snapshotEndTime", "snapshotIncrement", "snapshotUpdate"];

#[test]
fn snapshot_procedure() {
    let mut c = Core::new();
    for v in SNAP_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "playbackOptions -min 1 -max 24;");
    assert_eq!(ok(&mut c, "performSnapshot 2;"), json!("snapshot -constructionHistory 1 -startTime 1 -endTime 24 -increment 1 -update always"));
    ok(&mut c, "performSnapshot 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en snapshotStartField;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 2 snapshotRangeButtons; snapshotEnabling snapshotOptions 2;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en snapshotStartField;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v1 5 snapshotEndField; floatFieldGrp -e -v1 2 snapshotIncrementField; radioButtonGrp -e -sl 3 snapshotUpdateButtons;");
    ok(&mut c, "snapshotCallback snapshotOptions 0;");
    assert_eq!(ok(&mut c, "performSnapshot 2;"), json!("snapshot -constructionHistory 1 -startTime 1 -endTime 5 -increment 2 -update demand"));

    ok(&mut c, "polyCube -n snapBox; setKeyframe -t 1 -v 0 snapBox.tx; setKeyframe -t 5 -v 4 snapBox.tx; select -r snapBox;");
    ok(&mut c, "performSnapshot 0;");
    assert_eq!(ok(&mut c, "size(`ls -type snapshot`);"), json!(1));
    for v in SNAP_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    assert!(c.mel_checked("select -cl; performSnapshot 0;").is_err());
}

const PATH_VARS: &[&str] = &[
    "pathAnimTimeRange", "pathAnimStartTime", "pathAnimEndTime", "pathAnimParametric", "pathAnimFollow",
    "pathAnimFrontAxis", "pathAnimUpAxis", "pathAnimWorldUpType", "pathAnimWorldUpX", "pathAnimWorldUpY",
    "pathAnimWorldUpZ", "pathAnimWorldUpObject", "pathAnimInverseUp", "pathAnimInverseFront", "pathAnimBank",
    "pathAnimBankScale", "pathAnimBankLimit",
];

#[test]
fn path_animation_procedure() {
    let mut c = Core::new();
    for v in PATH_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "playbackOptions -min 1 -max 24;");
    assert_eq!(
        ok(&mut c, "performPathAnimation 2;"),
        json!("pathAnimation -fractionMode false -follow true -followAxis x -upAxis y -worldUpType \"vector\" -worldUpVector 0 1 0 -inverseUp false -inverseFront false -bank false -startTimeU 1 -endTimeU 24")
    );
    ok(&mut c, "performPathAnimation 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en pathAnimStartField;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 3 pathAnimRangeButtons; checkBoxGrp -e -v1 0 pathAnimFollowBox; pathAnimEnabling pathAnimationOptions 2;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en pathAnimEndField;"), json!(true));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -en pathAnimFrontButtons;"), json!(false));
    ok(&mut c, "floatFieldGrp -e -v1 10 pathAnimEndField; pathAnimationCallback pathAnimationOptions 0;");
    assert_eq!(ok(&mut c, "performPathAnimation 2;"), json!("pathAnimation -fractionMode false -follow false -startTimeU 1 -endTimeU 10"));

    ok(&mut c, "curve -n pathCrv -d 1 -p 0 0 0 -p 10 0 0; spaceLocator -n rider; select -r rider pathCrv; performPathAnimation 0;");
    assert_eq!(ok(&mut c, "size(`ls -type motionPath`);"), json!(1));
    ok(&mut c, "currentTime 10;");
    let x = num(ok(&mut c, "getAttr rider.tx;"));
    assert!((x - 10.0).abs() < 1e-3, "{x}");
    for v in PATH_VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
