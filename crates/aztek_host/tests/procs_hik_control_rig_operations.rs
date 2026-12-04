//! The HIK control rig operations: pinning state, rig look, stance, FK/IK sync and UI configuration.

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
            (f.len() >= 4 && f[3] == "hikControlRigOperations.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hikControlRigOperations;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_rig_operations_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source hikControlRigOperations;");
    ok(&mut c, "hikControlRigSetDefaultUIConfig();");
    assert_eq!(ok(&mut c, "optionVar -query hikControlRigLook;"), json!("stick"));
    ok(&mut c, "hikSetRigLook(\"box\");");
    assert_eq!(ok(&mut c, "optionVar -query hikControlRigLook;"), json!("box"));
    ok(&mut c, "hikSetRigLook(\"notALook\");");
    assert_eq!(ok(&mut c, "optionVar -query hikControlRigLook;"), json!("box"));
    let pin = ok(&mut c, "hikCreatePinningNode();");
    assert!(!pin.as_str().unwrap().is_empty());
    assert_eq!(ok(&mut c, "optionVar -query hikPinningState;"), pin);
    ok(&mut c, "hikConnectEffectorsToPinningState(\"pin1\", \"ctrl1\");");
    assert_eq!(ok(&mut c, "optionVar -query hikPinningControlSet;"), json!("ctrl1"));
    ok(&mut c, "hikDoHIKCharacterToolEffectorPinTState(\"char1\", 1); hikDoHIKCharacterToolEffectorPinRState(\"char1\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query hikEffectorPinT_char1;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query hikEffectorPinR_char1;"), json!(0));
    ok(&mut c, "hikGoToStancePose(\"char1\"); hikStancePose();");
    assert_eq!(ok(&mut c, "optionVar -query hikStanceCharacter;"), json!("char1"));
    ok(&mut c, "hikFKIKSync(\"set1\", \"fk1\", \"solver1\", \"ik1\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query hikFKIKSyncControlSet;"), json!("set1"));
    assert_eq!(ok(&mut c, "optionVar -query hikFKIKSyncStance;"), json!(0));
    ok(&mut c, "hikUpdateControlRigConfig(); hikLoadControlRigUIConfiguration(); hikControlRigWidgetFatalError(\"missing.xml\");");
    assert!(ok(&mut c, "optionVar -query hikControlRigConfigUpdates;").as_i64().unwrap() >= 1);
}
