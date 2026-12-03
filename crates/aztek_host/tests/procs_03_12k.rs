//! Key > Bake Simulation: performBakeSimulationArgList with its option box, performBakeSimulation and
//! doBakeSimulationArgList.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "bakeSimulationTimeRange", "bakeSimulationStart", "bakeSimulationEnd", "bakeSimulationBy",
    "bakeSimulationHierarchy", "bakeSimulationChannels", "bakeSimulationControlPoints", "bakeSimulationShapes",
    "bakeSimulationDisableImplicitControl", "bakeSimulationSmart", "bakeSimulationSmartFidelity",
    "bakeSimulationPreserveOutsideKeys", "bakeSimulationSparse", "bakeSimulationMinimizeRotation",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

fn setup(c: &mut Core) {
    ok(c, "polyCube -n bk; setKeyframe -t 1 -v 0 bk.tx; setKeyframe -t 10 -v 10 bk.tx; polyCube -n bt; parentConstraint bk bt; select -r bt;");
}

#[test]
fn bake_simulation_procedures() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);
    assert_eq!(
        ok(&mut c, "performBakeSimulation 2;"),
        json!("doBakeSimulationArgList 2 { \"1\",\"1\",\"10\",\"1\",\"0\",\"0\",\"1\",\"1\",\"0\",\"0\",\"5\",\"0\",\"0\",\"1\" }")
    );

    // Frames 1 to 10, every frame keyed, following what the constraint gave.
    ok(&mut c, "optionVar -iv bakeSimulationTimeRange 2; performBakeSimulation 0;");
    assert_eq!(ok(&mut c, "keyframe -q -kc bt.tx;"), json!(10));
    ok(&mut c, "currentTime 5;");
    let want = ok(&mut c, "getAttr bk.tx;").as_f64().unwrap();
    assert!((ok(&mut c, "getAttr bt.tx;").as_f64().unwrap() - want).abs() < 1e-6);

    // Commands before and after, from the version 2 list.
    ok(&mut c, "polyCube -n b2; parentConstraint bk b2; select -r b2;");
    ok(&mut c, "performBakeSimulationArgList(\"2\", {\"0\", \"\", \"optionVar -iv bakeSimPre 1\", \"optionVar -iv bakeSimPost 2\"});");
    assert_eq!(ok(&mut c, "optionVar -q bakeSimPre;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q bakeSimPost;"), json!(2));
    ok(&mut c, "optionVar -remove bakeSimPre; optionVar -remove bakeSimPost;");

    // Smart bake keeps only the keys the source had.
    ok(&mut c, "polyCube -n b3; parentConstraint bk b3; select -r b3; optionVar -iv bakeSimulationSmart 1; performBakeSimulation 0;");
    assert_eq!(ok(&mut c, "keyframe -q -kc b3.tx;"), json!(2));

    // The version 1 list is doBakeSimulation's arguments.
    ok(&mut c, "polyCube -n b4; parentConstraint bk b4; select -r b4;");
    assert_eq!(ok(&mut c, "doBakeSimulationArgList(\"1\", {\"0\", \"1\", \"5\", \"1\", \"0\", \"0\", \"1\", \"1\", \"0\"});"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -kc b4.tx;"), json!(5));
    assert!(c.mel_checked("doBakeSimulationArgList(\"1\", {\"0\"});").is_err());
    clear(&mut c);
}

#[test]
fn bake_simulation_option_box() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "performBakeSimulation 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en bakeSimulationStartField;"), json!(false));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en bakeSimulationFidelityField;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 2 bakeSimulationTimeRangeRadio; checkBoxGrp -e -v1 1 bakeSimulationSmartBox; bakeSimulationWidgetsEnable \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en bakeSimulationStartField;"), json!(true));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en bakeSimulationFidelityField;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v1 3 bakeSimulationByField; bakeSimulationCallback bakeSimulationOptions 0 \"\" \"\" \"\";");
    assert_eq!(
        ok(&mut c, "performBakeSimulation 2;"),
        json!("doBakeSimulationArgList 2 { \"0\",\"1\",\"10\",\"3\",\"0\",\"0\",\"1\",\"1\",\"0\",\"1\",\"5\",\"0\",\"0\",\"1\" }")
    );
    // The start and end overrides fill the fields without changing the stored settings.
    ok(&mut c, "bakeSimulationSetup bakeSimulationOptions \"\" 0 \"20\" \"30\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 bakeSimulationStartField;"), json!(20.0));
    assert_eq!(ok(&mut c, "optionVar -q bakeSimulationStart;"), json!(1.0));
    ok(&mut c, "bakeSimulationSetup bakeSimulationOptions \"\" 1 \"\" \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl bakeSimulationTimeRangeRadio;"), json!(1));
    clear(&mut c);
}
