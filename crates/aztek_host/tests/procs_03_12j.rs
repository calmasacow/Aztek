//! Animation layer and display layer perform procedures: performAnimLayerMerge with its option box,
//! performAnimLayerAddObjects, performAnimLayerRemoveObjects and performCreateDisplayLayer with its option box.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const MERGE: &[&str] = &[
    "animLayerMergeTo", "animLayerMergeIncludeChildren", "animLayerMergeResultMode", "animLayerMergeDeleteBaked",
    "animLayerMergeSmart", "animLayerMergeSampleBy", "animLayerMergeFidelity",
];

#[test]
fn add_remove_and_merge_layers() {
    let mut c = Core::new();
    remove(&mut c, MERGE);
    assert_eq!(ok(&mut c, "performAnimLayerAddObjects 2;"), json!("animLayer -edit -addSelectedObjects"));
    assert_eq!(ok(&mut c, "performAnimLayerRemoveObjects 2;"), json!("animLayer -edit -removeSelectedObjects"));
    assert!(c.mel_checked("polyCube -n la; select -r la; performAnimLayerAddObjects 0;").is_err());

    ok(&mut c, "animLayer L1; animLayer -e -selected 1 L1; select -r la; performAnimLayerAddObjects 0;");
    assert!(ok(&mut c, "animLayer -q -attribute L1;").as_array().is_some_and(|a| !a.is_empty()));
    ok(&mut c, "select -r la; performAnimLayerRemoveObjects 0;");
    assert_eq!(ok(&mut c, "size(`animLayer -q -attribute L1`);"), json!(0));

    assert_eq!(
        ok(&mut c, "performAnimLayerMerge 2;"),
        json!("animLayerMerge -mergeTo bottom -includeChildren 1 -resultLayerMode automatic -deleteBaked 1 -sampleBy 1")
    );
    // A keyed layer merged down into the base goes away, leaving its animation on the base curve.
    ok(&mut c, "select -r la; animLayer -e -addSelectedObjects L1; setKeyframe -animLayer L1 -t 1 -v 3 la.tx;");
    ok(&mut c, "performAnimLayerMerge 0;");
    assert_eq!(ok(&mut c, "objExists L1;"), json!(false));
    ok(&mut c, "currentTime 1;");
    assert_eq!(ok(&mut c, "getAttr la.tx;"), json!(3.0));
    ok(&mut c, "select -cl;");
    assert!(c.mel_checked("performAnimLayerMerge 0;").is_err());

    ok(&mut c, "performAnimLayerMerge 1; radioButtonGrp -e -sl 2 animLayerMergeSamplingRadio; animLayerMergeRefreshStates;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en animLayerMergeSampleField;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 1 animLayerMergeToRadio; radioButtonGrp -e -sl 3 animLayerMergeModeRadio; animLayerMergeCallback animLayerMergeOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performAnimLayerMerge 2;"),
        json!("animLayerMerge -mergeTo top -includeChildren 1 -resultLayerMode override -deleteBaked 1 -sampleBy 1 -smart 1 -fidelity 0.01")
    );
    ok(&mut c, "animLayerMergeSetup animLayerMergeOptionsLayout 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl animLayerMergeSamplingRadio;"), json!(1));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en animLayerMergeSampleField;"), json!(true));
    remove(&mut c, MERGE);
}

const DISPLAY: &[&str] = &[
    "createDisplayLayerName", "createDisplayLayerEmpty", "createDisplayLayerMakeCurrent", "createDisplayLayerNoRecurse",
];

#[test]
fn create_display_layer_procedure() {
    let mut c = Core::new();
    remove(&mut c, DISPLAY);
    assert_eq!(ok(&mut c, "performCreateDisplayLayer 2;"), json!("createDisplayLayer"));
    ok(&mut c, "polyCube -n dl; select -r dl; performCreateDisplayLayer 0;");
    let layers = ok(&mut c, "ls -type displayLayer;");
    let made: Vec<&str> = layers.as_array().unwrap().iter().filter_map(|v| v.as_str()).filter(|n| *n != "defaultLayer").collect();
    assert_eq!(made.len(), 1, "{layers}");
    let members = ok(&mut c, &format!("editDisplayLayerMembers -q {};", made[0]));
    assert!(members.as_array().unwrap().contains(&json!("dl")), "{members}");

    ok(&mut c, "performCreateDisplayLayer 1; textFieldGrp -e -tx \"props\" createDisplayLayerNameField; radioButtonGrp -e -sl 2 createDisplayLayerMembersRadio;");
    ok(&mut c, "createDisplayLayerCallback createDisplayLayerOptions 0;");
    assert_eq!(ok(&mut c, "performCreateDisplayLayer 2;"), json!("createDisplayLayer -name \"props\" -empty"));
    ok(&mut c, "select -r dl; performCreateDisplayLayer 0;");
    assert_eq!(ok(&mut c, "objExists props;"), json!(true));
    assert_eq!(ok(&mut c, "size(`editDisplayLayerMembers -q props`);"), json!(0));
    ok(&mut c, "createDisplayLayerSetup createDisplayLayerOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -tx createDisplayLayerNameField;"), json!(""));
    remove(&mut c, DISPLAY);
}
