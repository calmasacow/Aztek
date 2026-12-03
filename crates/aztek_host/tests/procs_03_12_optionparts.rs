//! Option box parts of perform procedures done before: the constraint option boxes' Setup and Callback under the
//! reference's names, updateAlignMode, updateThreshold, polySmoothVisibility, and the Go to Bind Pose and Remove Unused
//! Influences option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn constraint_option_boxes() {
    let mut c = Core::new();
    for t in ["point", "orient", "parent", "scale", "geometry", "poleVector"] {
        let cap = format!("{}{}", t[..1].to_uppercase(), &t[1..]);
        ok(&mut c, &format!("perform{cap}Constraint 1;"));
        ok(&mut c, &format!("{t}ConstraintSetup {t}ConstraintOptions 1; {t}ConstraintCallback {t}ConstraintOptions 0;"));
        // The kept settings are the factory ones again.
        let fresh = ok(&mut c, &format!("perform{cap}Constraint 2;"));
        ok(&mut c, &format!("{t}ConstraintSetup {t}ConstraintOptions 0; {t}ConstraintCallback {t}ConstraintOptions 0;"));
        assert_eq!(ok(&mut c, &format!("perform{cap}Constraint 2;")), fresh);
    }
    ok(&mut c, "spaceLocator -n a; spaceLocator -n b; select -r a b; performPointConstraint 1; pointConstraintCallback pointConstraintOptions 1;");
    assert_eq!(ok(&mut c, "ls -type pointConstraint;").as_array().unwrap().len(), 1);
}

#[test]
fn align_mirror_and_smooth_controls() {
    let mut c = Core::new();
    ok(&mut c, "performAlignObjects 1;");
    ok(&mut c, "updateAlignMode \"Dist\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable alignObjectsToButtons;"), json!(false));
    ok(&mut c, "updateAlignMode \"Mid\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable alignObjectsToButtons;"), json!(true));

    ok(&mut c, "performPolyMirror 1; optionMenuGrp -e -select 1 polyMirrorMergeMenu; updateThreshold;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polyMirrorThresholdSlider;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -select 2 polyMirrorMergeMenu; updateThreshold;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polyMirrorThresholdSlider;"), json!(true));

    ok(&mut c, "performPolySmooth 1; radioButtonGrp -e -select 2 polySmoothMethodRadio; polySmoothVisibility;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -enable polySmoothDivisionsSlider;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -select 1 polySmoothMethodRadio; polySmoothVisibility;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -enable polySmoothDivisionsSlider;"), json!(true));
}

#[test]
fn bind_pose_and_unused_influences_boxes() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "performGotoBindPose 2;"), json!("doGotoBindPoseArgList 1 { }"));
    assert_eq!(ok(&mut c, "performRemoveUnusedInfluences 2;"), json!("doRemoveUnusedInfluencesArgList 1 { }"));
    ok(&mut c, "select -cl; joint -n j1 -p 0 0 0; joint -n j2 -p 0 2 0; polyCube -n m -h 2; move 0 1 0 m; skinCluster -n sk j1 j2 m;");
    ok(&mut c, "setAttr j2.rz 40; select -r j1; performGotoBindPose 1; gotoBindPoseSetup gotoBindPoseOptionsLayout 1;");
    ok(&mut c, "gotoBindPoseCallback gotoBindPoseOptionsLayout 1;");
    assert!(ok(&mut c, "getAttr j2.rz;").as_f64().unwrap().abs() < 1e-6);
    ok(&mut c, "select -cl; joint -n j3 -p 9 9 9; skinCluster -e -ai j3 -wt 0 sk; select -r m; performRemoveUnusedInfluences 1;");
    ok(&mut c, "removeUnusedInfluencesSetup removeUnusedInfluencesOptionsLayout 1; removeUnusedInfluencesCallback removeUnusedInfluencesOptionsLayout 1;");
    assert_eq!(ok(&mut c, "skinCluster -q -inf sk;").as_array().unwrap().len(), 2);
}
