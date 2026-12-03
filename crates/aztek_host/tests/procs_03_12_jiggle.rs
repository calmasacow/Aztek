//! Deform > Jiggle: performJiggle with its option box.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &["Stiffness", "Damping", "Weight", "MotionMultiplier", "Enable", "OnlyAfterStart"];

#[test]
fn perform_jiggle() {
    let mut c = Core::new();
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove jiggle{v};"));
    }
    assert_eq!(
        ok(&mut c, "performJiggle 2;"),
        json!("jiggle -enable 0 -stiffness 0.5 -damping 0.5 -jiggleWeight 1 -motionMultiplier 1")
    );
    assert!(c.mel_checked("select -cl; performJiggle 0;").is_err());
    ok(&mut c, "polyCube -n jc; select -r jc; performJiggle 0;");
    assert_eq!(ok(&mut c, "ls -type jiggle;").as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, "getAttr jiggle1.stiffness;"), json!(0.5));

    ok(&mut c, "performJiggle 1; floatSliderGrp -e -v 0.2 jiggleStiffnessControl;");
    ok(&mut c, "checkBoxGrp -e -v2 1 jiggleEnableControl; jiggleCallback jiggleTabs 0;");
    assert_eq!(
        ok(&mut c, "performJiggle 2;"),
        json!("jiggle -enable 2 -stiffness 0.2 -damping 0.5 -jiggleWeight 1 -motionMultiplier 1")
    );
    ok(&mut c, "select -r jc; jiggleCallback jiggleTabs 1;");
    assert_eq!(ok(&mut c, "getAttr jiggle2.stiffness;"), json!(0.2));
    assert_eq!(ok(&mut c, "getAttr jiggle2.enable;"), json!(2));
    ok(&mut c, "checkBoxGrp -e -v1 0 jiggleEnableControl; jiggleCallback jiggleTabs 0;");
    assert!(ok(&mut c, "performJiggle 2;").as_str().unwrap().starts_with("jiggle -enable 1 "));
    ok(&mut c, "jiggleSetup jiggleTabs 1 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v jiggleStiffnessControl;"), json!(0.5));
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove jiggle{v};"));
    }
}
