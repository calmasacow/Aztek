//! Humanoid IK rig creation: the control rig, its FK controls and IK effectors, the state readers and writers, the
//! align and double-evaluation links, and the auxiliary effectors and pivots.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rig(c: &mut Core) {
    ok(
        c,
        "source hikGlobalUtils; source hikControlRigUtils; source hikCharacterControlsUtils; source hikSkeletonUtils; source hikRigCreationUtils;",
    );
    ok(c, "hikCreateSkeleton -name Rig -character true; hikSetCurrentCharacter(\"Rig\"); hikDoCreateControlRig(\"Rig\", 1.0);");
}

#[test]
fn rig_controls_and_effectors() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(
        ok(
            &mut c,
            "string $n = hikCreateControlRigNode(); nodeType $n;"
        ),
        json!("HIKControlSetNode")
    );
    assert_eq!(
        ok(&mut c, "hikDoCreateControlRig(\"Rig\", 1.0);"),
        json!("Rig_ControlRig")
    );
    ok(&mut c, "hikCreateControlRigWithScale();");
    assert_eq!(
        ok(&mut c, "hikGetControlRig(\"Rig\");"),
        json!("Rig_ControlRig")
    );

    ok(
        &mut c,
        "hikAddFkToControlRig(\"Rig_ControlRig\", \"Rig_Ctrl_Hips\", 0);",
    );
    assert_eq!(
        ok(&mut c, "attributeExists \"ControlSet\" \"Rig_Ctrl_Hips\";"),
        json!(1)
    );
    ok(
        &mut c,
        "hikAddIkToControlRig(\"Rig_ControlRig\", \"Rig_Ctrl_LeftHandEffector\", 3, 0);",
    );
    assert_eq!(
        ok(
            &mut c,
            "attributeExists \"ControlSet\" \"Rig_Ctrl_LeftHandEffector\";"
        ),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "attributeExists \"pull\" \"Rig_Ctrl_LeftHandEffector\";"
        ),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "attributeExists \"stiffness\" \"Rig_Ctrl_LeftHandEffector\";"
        ),
        json!(1)
    );
}

#[test]
fn state_readers_and_writers() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(
        ok(
            &mut c,
            "string $n = hikBuildFKFromState(\"Rig_ControlRig\", \"\"); nodeType $n;"
        ),
        json!("HIKState2FK")
    );
    assert_eq!(
        ok(
            &mut c,
            "string $n = hikBuildStateFromFK(\"Rig_ControlRig\"); nodeType $n;"
        ),
        json!("HIKFK2State")
    );
    assert_eq!(
        ok(
            &mut c,
            "string $n = hikBuildStateFromEffector(\"Rig_ControlRig\"); nodeType $n;"
        ),
        json!("HIKEffector2State")
    );
    assert_eq!(
        ok(&mut c, "string $n = hikBuildEffectorFromCharacterState(\"HIKFK2State1\", \"Rig_ControlRig\", \"\"); nodeType $n;"),
        json!("HIKEffectorFromCharacter")
    );
    assert_eq!(
        ok(
            &mut c,
            "string $s[] = hikBuildFKIKSyncFromState(\"HIKFK2State1\", \"Rig_ControlRig\"); size($s) + \",\" + nodeType($s[0]) + \",\" + nodeType($s[1]);"
        ),
        json!("2,HIKState2FK,HIKState2Effector")
    );

    ok(&mut c, "hikControlRigAddAlignSupport(\"Rig_ControlRig\");");
    assert_eq!(
        ok(&mut c, "optionVar -query hikRigAlign_Rig_ControlRig;"),
        json!(1)
    );
    ok(
        &mut c,
        "hikControlRigAddDoubleEvalSupport(\"Rig_ControlRig\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query hikRigDoubleEval_Rig_ControlRig;"),
        json!(1)
    );

    let readers = ok(
        &mut c,
        "hikGetEffectorFromCharacterStateFromCharacter(\"Rig\");",
    );
    assert!(
        readers.as_array().is_some_and(|a| !a.is_empty()),
        "{readers}"
    );
}

#[test]
fn auxiliaries() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);
    ok(
        &mut c,
        "hikAddIkToControlRig(\"Rig_ControlRig\", \"Rig_Ctrl_LeftHandEffector\", 3, 0);",
    );

    ok(
        &mut c,
        "hikCreateAuxEffector(\"Rig_Ctrl_LeftHandEffector\");",
    );
    assert_eq!(
        ok(&mut c, "objExists Rig_Ctrl_LeftHandEffectorAux1;"),
        json!(true)
    );
    ok(&mut c, "hikCreateAuxPivot(\"Rig_Ctrl_LeftHandEffector\");");
    assert_eq!(
        ok(&mut c, "objExists Rig_Ctrl_LeftHandEffectorPivot1;"),
        json!(true)
    );

    ok(
        &mut c,
        "string $a[] = `duplicate \"Rig_Ctrl_LeftHandEffector\"`; hikCreateAuxEffectorFromNode(\"Rig\", 3, $a[0]);",
    );
    assert_eq!(
        ok(&mut c, "attributeExists \"auxEffector\" $a[0];"),
        json!(1)
    );
    ok(
        &mut c,
        "string $p[] = `duplicate \"Rig_Ctrl_LeftHandEffector\"`; hikCreateAuxPivotFromNode(\"Rig\", 3, $p[0]);",
    );
    assert_eq!(
        ok(&mut c, "attributeExists \"auxEffector\" $p[0];"),
        json!(1)
    );
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/hik_rig_creation_utils.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
