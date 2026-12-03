//! Edit > Scale Keys and Snap Keys, Key > Set Breakdown, the older Bake Results and Set Key entries:
//! performScaleKeyArgList, performScaleKey, performSnapKeyArgList, performSetBreakdown, performBakeResults and
//! performSetKeyframe with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "scaleKeyTimeRange", "scaleKeyStartTime", "scaleKeyEndTime", "scaleKeyHierarchy", "scaleKeyChannels",
    "scaleKeyControlPoints", "scaleKeyShapes", "scaleKeyMode", "scaleKeyTimeScale", "scaleKeyTimePivot",
    "scaleKeyValueScale", "scaleKeyValuePivot", "scaleKeyNewStartTime", "scaleKeyNewEndTime", "snapKeyTimeRange",
    "snapKeyStartTime", "snapKeyEndTime", "snapKeyHierarchy", "snapKeyChannels", "snapKeyControlPoints",
    "snapKeyShapes", "snapKeyWhat", "snapKeyTimeMultiple", "snapKeyValueMultiple", "setBreakdownHierarchy",
    "setBreakdownChannels", "setBreakdownControlPoints", "setBreakdownShapes", "bakeResultsTimeRange",
    "bakeResultsStart", "bakeResultsEnd", "bakeResultsSampleBy", "bakeResultsHierarchy", "bakeResultsChannels",
    "bakeResultsControlPoints", "bakeResultsShapes", "bakeResultsDisableImplicitControl",
    "bakeResultsPreserveOutsideKeys", "bakeResultsSparse",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

fn times(c: &mut Core, plug: &str) -> Vec<f64> {
    let v = ok(c, &format!("keyframe -q -timeChange {plug};"));
    v.as_array().unwrap().iter().map(|t| t.as_f64().unwrap()).collect()
}

fn values(c: &mut Core, plug: &str) -> Vec<f64> {
    let v = ok(c, &format!("keyframe -q -valueChange {plug};"));
    v.as_array().unwrap().iter().map(|t| t.as_f64().unwrap()).collect()
}

fn setup(c: &mut Core) {
    ok(c, "polyCube -n kk; setKeyframe -t 1 -v 0 kk.tx; setKeyframe -t 5 -v 5 kk.tx; setKeyframe -t 10 -v 10 kk.tx; select -r kk;");
}

#[test]
fn scale_keys() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);
    assert_eq!(
        ok(&mut c, "performScaleKeyArgList(\"1\", {\"2\", \"\", \"1\"});"),
        json!("scaleKey -hierarchy none -controlPoints 0 -shape 1 -timeScale 1 -timePivot 0 -valueScale 1 -valuePivot 0 \"kk\"")
    );
    assert_eq!(ok(&mut c, "performScaleKey 2 \"\";"), ok(&mut c, "performScaleKeyArgList(\"1\", {\"2\", \"\", \"1\"});"));

    // The option box sets a time scale of 2 about frame 0 and runs it.
    ok(&mut c, "performScaleKeyArgList(\"1\", {\"1\", \"\", \"1\"});");
    ok(&mut c, "floatFieldGrp -e -v1 2 -v2 0 scaleKeyTimeFields; scaleKeyCallback scaleKeyOptions 1 \"\" 0 1;");
    assert_eq!(times(&mut c, "kk.tx"), vec![2.0, 10.0, 20.0]);
    assert_eq!(ok(&mut c, "optionVar -q scaleKeyTimeScale;"), json!(2.0));

    // To a new range.
    ok(&mut c, "optionVar -iv scaleKeyMode 2 -fv scaleKeyNewStartTime 0 -fv scaleKeyNewEndTime 9;");
    ok(&mut c, "select -r kk; performScaleKey 0 \"\";");
    assert_eq!(times(&mut c, "kk.tx"), vec![0.0, 4.0, 9.0]);

    ok(&mut c, "scaleKeySetup scaleKeyOptions \"\" 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select scaleKeyModeRadio;"), json!(1));
    clear(&mut c);
}

#[test]
fn snap_keys() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "polyCube -n kk; setKeyframe -t 1.4 -v 0.3 kk.tx; setKeyframe -t 5.6 -v 4.6 kk.tx; select -r kk;");
    assert_eq!(
        ok(&mut c, "performSnapKeyArgList(1, {\"2\", \"\", \"1\"});"),
        json!("snapKey -hierarchy none -controlPoints 0 -shape 1 -timeMultiple 1 -valueMultiple 0 \"kk\"")
    );
    ok(&mut c, "performSnapKeyArgList(1, {\"0\", \"\", \"1\"});");
    assert_eq!(times(&mut c, "kk.tx"), vec![1.0, 6.0]);
    assert_eq!(values(&mut c, "kk.tx"), vec![0.3, 4.6]);

    // Both, through the option box.
    ok(&mut c, "performSnapKeyArgList(1, {\"1\", \"\", \"1\"});");
    ok(&mut c, "radioButtonGrp -e -select 3 snapKeyWhatRadio; snapKeyCallback snapKeyOptions 1 \"\" 1 0 0;");
    assert_eq!(values(&mut c, "kk.tx"), vec![0.0, 5.0]);
    assert_eq!(ok(&mut c, "optionVar -q snapKeyWhat;"), json!(3));
    ok(&mut c, "snapKeySetup snapKeyOptions \"\" 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select snapKeyWhatRadio;"), json!(1));
    clear(&mut c);
}

#[test]
fn set_breakdown() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);
    assert_eq!(
        ok(&mut c, "performSetBreakdown 2 \"\";"),
        json!("setKeyframe -breakdown 1 -hierarchy none -controlPoints 0 -shape 1")
    );
    ok(&mut c, "currentTime 3; performSetBreakdown 0 \"\";");
    assert_eq!(times(&mut c, "kk.tx"), vec![1.0, 3.0, 5.0, 10.0]);
    assert_eq!(ok(&mut c, "keyframe -q -t 3 -breakdown kk.tx;"), json!([3.0]));

    ok(&mut c, "performSetBreakdown 1 \"\";");
    ok(&mut c, "radioButtonGrp -e -select 2 setBreakdownHierarchyRadio; setBreakdownCallback setBreakdownOptionsLayout 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q setBreakdownHierarchy;"), json!(2));
    ok(&mut c, "breakdownEnabling setBreakdownOptionsLayout 0;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable setBreakdownIncludeBoxes;"), json!(false));
    ok(&mut c, "setBreakdownSetup setBreakdownOptionsLayout 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select setBreakdownHierarchyRadio;"), json!(1));
    clear(&mut c);
}

#[test]
fn bake_results_and_set_key() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "playbackOptions -min 1 -max 4;");
    assert_eq!(
        ok(&mut c, "performBakeResults 2 \"-minimizeRotation 1\";"),
        json!("bakeResults -simulation 0 -time \"1:4\" -sampleBy 1 -hierarchy none -controlPoints 0 -shape 1 -disableImplicitControl 1 -preserveOutsideKeys 0 -sparseAnimCurveBake 0 -minimizeRotation 1")
    );
    ok(&mut c, "polyCube -n src; polyCube -n dst; setKeyframe -t 1 -v 0 src.tx; setKeyframe -t 4 -v 3 src.tx; connectAttr src.tx dst.tx; select -r dst;");
    ok(&mut c, "performBakeResults 0 \"\";");
    assert_eq!(times(&mut c, "dst.tx"), vec![1.0, 2.0, 3.0, 4.0]);

    ok(&mut c, "performBakeResults 1 \"\";");
    ok(&mut c, "floatFieldGrp -e -v1 2 bakeResultsSampleByField; bakeResultsCallback bakeResultsOptions 0 \"\" 0;");
    assert_eq!(ok(&mut c, "optionVar -q bakeResultsSampleBy;"), json!(2.0));
    ok(&mut c, "bakeResultsSetup bakeResultsOptions 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 bakeResultsSampleByField;"), json!(1.0));

    // performSetKeyframe hands on to performSetKeyframeArgList.
    assert_eq!(ok(&mut c, "performSetKeyframe 2;"), ok(&mut c, "performSetKeyframeArgList(\"1\", {\"2\", \"\"});"));
    clear(&mut c);
}
