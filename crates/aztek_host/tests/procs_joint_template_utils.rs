//! The joint template helpers: degrees of freedom, damping controls and puppet-part dimming.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "jointTemplateUtils.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source jointTemplateUtils;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_joint_helpers_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source jointTemplateUtils;");
    ok(&mut c, "joint -n jtJoint; setAttr jtJoint.jointTypeX 1; setAttr jtJoint.jointTypeY 1; setAttr jtJoint.jointTypeZ 0;");
    ok(&mut c, "setJointDOFState(\"jtJoint.jointTypeX\", \"jtJoint.jointTypeY\", \"jtJoint.jointTypeZ\");");
    assert_eq!(ok(&mut c, "optionVar -query jointDOFState;"), json!("xy"));

    ok(&mut c, "window jtWin; columnLayout jtLayout;");
    ok(&mut c, "AEjointTypeNew(\"jtJoint.jointTypeX\", \"jtJoint.jointTypeY\", \"jtJoint.jointTypeZ\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists jointTypeBoxes;"), json!(true));
    ok(&mut c, "AEjointTypeReplace(\"jtJoint.jointTypeX\", \"jtJoint.jointTypeY\", \"jtJoint.jointTypeZ\");");
    ok(&mut c, "AEminRotateDampRangeNew(\"jtJoint.rotateX\"); AEmaxRotateDampRangeNew(\"jtJoint.rotateY\"); AEminRotateDampStrengthNew(\"jtJoint.rotateZ\"); AEmaxRotateDampStrengthNew(\"jtJoint.rotateX\");");
    assert_eq!(ok(&mut c, "optionVar -query minRotateDampRangeGrpAttr;"), json!("jtJoint.rotateX"));
    assert_eq!(ok(&mut c, "optionVar -query maxRotateDampStrengthGrpAttr;"), json!("jtJoint.rotateX"));
    ok(&mut c, "AEminRotateDampRangeReplace(\"jtJoint.rotateY\"); AEmaxRotateDampRangeReplace(\"jtJoint.rotateZ\"); AEminRotateDampStrengthReplace(\"jtJoint.rotateX\"); AEmaxRotateDampStrengthReplace(\"jtJoint.rotateY\");");
    ok(&mut c, "checkPuppetPartOther(\"jtJoint\");");
    assert_eq!(ok(&mut c, "optionVar -query jointPuppetOtherDim;"), json!(1));
}
