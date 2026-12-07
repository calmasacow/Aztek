use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|err| panic!("{source}: {err}"))
}

#[test]
fn rotate_only_fk_lookup() {
    let mut core = Core::new();
    assert!(core
        .mel_checked(r#"source "hikControlRigUtils.mel";"#)
        .is_ok());
    assert_eq!(core.mel("exists hikIsRotateOnlyFK;"), json!(1));
    assert!(core
        .mel("whatIs hikIsRotateOnlyFK;")
        .as_str()
        .unwrap()
        .ends_with("hikControlRigUtils.mel"));
    for (node_id, expected) in [(0, 0), (1, 0), (2, 1), (48, 1), (49, 0), (50, 1), (-1, 1)] {
        let result = core
            .mel_checked(&format!("hikIsRotateOnlyFK({node_id});"))
            .unwrap();
        assert_eq!(result, json!(expected), "node ID {node_id}");
    }
}

fn expect(core: &mut Core, source: &str, expected: Value) {
    assert_eq!(mel(core, source), expected, "{source}");
}

#[test]
fn control_rig_connections_and_selection() {
    let mut core = Core::new();
    mel(&mut core, "source hikControlRigUtils;");
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"hikControlRigUtils.mel") {
            assert_eq!(mel(&mut core, &format!("exists {};", fields[0])), json!(1));
        }
    }
    mel(&mut core, "hikCreateSkeleton -name Probe -character true;");
    expect(&mut core, r#"hikGetControlRig("Probe");"#, json!(""));
    expect(&mut core, r#"hikGetRigIKNodes("Probe");"#, json!([]));
    mel(&mut core, "hikCreateControlRig Probe;");
    expect(
        &mut core,
        r#"hikGetControlRig("Probe");"#,
        json!("Probe_ControlRig"),
    );
    expect(
        &mut core,
        r#"hikGetControlRigFromRigElement("Probe_Ctrl_Hips");"#,
        json!("Probe_ControlRig"),
    );
    expect(
        &mut core,
        r#"hikGetControlRigFromEffector("Probe_Ctrl_LeftHandEffector");"#,
        json!("Probe_ControlRig"),
    );
    let fk = mel(
        &mut core,
        r#"hikGetFkNodesFromControlRig("Probe_ControlRig");"#,
    );
    assert_eq!(fk[0], json!("Probe_Ctrl_Reference"));
    expect(&mut core, r#"hikGetRigFkNodes("Probe", 1);"#, fk.clone());
    expect(
        &mut core,
        r#"hikGetRigFKNodes("Probe", 0);"#,
        json!(fk.as_array().unwrap()[1..]),
    );
    let ik = json!([
        "Probe_Ctrl_LeftAnkleEffector",
        "Probe_Ctrl_RightAnkleEffector",
        "Probe_Ctrl_LeftHandEffector",
        "Probe_Ctrl_RightHandEffector"
    ]);
    expect(
        &mut core,
        r#"hikGetIkNodesFromControlRig("Probe_ControlRig", 1);"#,
        ik.clone(),
    );
    expect(&mut core, r#"hikGetRigIKNodes("Probe");"#, ik.clone());
    mel(
        &mut core,
        "setAttr Probe_Ctrl_LeftHandEffector.effectorID 0;",
    );
    expect(
        &mut core,
        r#"hikGetIKEffectorNode("Probe", 3);"#,
        ik[2].clone(),
    );
    expect(&mut core, r#"hikGetIKEffectorNode("Probe", 0);"#, json!(""));
    mel(
        &mut core,
        "setAttr Probe_Ctrl_LeftHandEffector.effectorID 3;",
    );
    expect(
        &mut core,
        r#"hikGetIKEffectorNode("Probe", 99);"#,
        json!(""),
    );
    expect(
        &mut core,
        r#"hikGetBaseEffector("Probe_Ctrl_LeftHandEffector");"#,
        ik[2].clone(),
    );
    expect(
        &mut core,
        r#"hikGetEffectorID("Probe_Ctrl_LeftHandEffector");"#,
        json!(3),
    );
    expect(
        &mut core,
        r#"hikIsAuxiliary("Probe_Ctrl_LeftHandEffector");"#,
        json!(0),
    );
    expect(
        &mut core,
        r#"hikGetSrcOnEffector("Probe_Ctrl_LeftHandEffector.translateX");"#,
        json!("Probe_Ctrl_LeftHandEffector.translateX"),
    );
    mel(
        &mut core,
        "select -replace Probe_Ctrl_LeftHandEffector Probe_Ctrl_RightAnkleEffector;",
    );
    mel(&mut core, "optionVar -intValue keyFullBody 2;");
    expect(
        &mut core,
        r#"hikGetBodyPartSelectionMask("Probe_ControlRig", 0);"#,
        json!(36),
    );
    mel(&mut core, "optionVar -intValue keyFullBody 3;");
    expect(
        &mut core,
        r#"hikGetBodyPartSelectionMask("Probe_ControlRig", 0);"#,
        json!(65535),
    );
    let solver = mel(&mut core, r#"hikGetOrBuildSolverNode("Probe");"#);
    assert_eq!(solver, json!("HIKSolverNode1"));
    expect(
        &mut core,
        r#"hikGetOrBuildSolverNode("Probe");"#,
        solver.clone(),
    );
    expect(
        &mut core,
        r#"hikGetFKWriterAndSolverNode("Probe_ControlRig");"#,
        json!(["HIKState2FK1", "HIKSolverNode1"]),
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!("HIKState2Effector1"),
    );
    expect(
        &mut core,
        r#"hikGetSolverFromNode("HIKState2FK1");"#,
        solver.clone(),
    );
    expect(
        &mut core,
        r#"hikGetSolverFromNode("HIKState2Effector1");"#,
        json!(""),
    );
    mel(
        &mut core,
        r#"
        createNode transform -name probeAux;
        addAttr -longName ControlSet -attributeType message probeAux;
        addAttr -longName auxEffector -attributeType bool -defaultValue true probeAux;
        addAttr -longName auxiliaries -attributeType message -multi Probe_Ctrl_LeftHandEffector;
        connectAttr probeAux.ControlSet Probe_ControlRig.LeftWristEffector[2];
        connectAttr probeAux.message Probe_Ctrl_LeftHandEffector.auxiliaries[2];"#,
    );
    mel(
        &mut core,
        r#"disconnectAttr HIKEffectorFromCharacter1.OutputEffectorState HIKState2Effector1.InputEffectorState;"#,
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!(""),
    );
    mel(&mut core, "undo;");
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!("HIKState2Effector1"),
    );
    expect(&mut core, r#"hikIsAuxiliary("probeAux");"#, json!(1));
    expect(
        &mut core,
        r#"hikGetBaseEffector("probeAux");"#,
        ik[2].clone(),
    );
    expect(
        &mut core,
        r#"hikGetIkNodesFromControlRig("Probe_ControlRig", 1);"#,
        json!([
            "Probe_Ctrl_LeftAnkleEffector",
            "Probe_Ctrl_RightAnkleEffector",
            "Probe_Ctrl_LeftHandEffector",
            "probeAux",
            "Probe_Ctrl_RightHandEffector"
        ]),
    );
    mel(
        &mut core,
        r#"createNode transform -name sibling;
        addAttr -longName ControlSet -attributeType message sibling;
        connectAttr sibling.ControlSet Probe_ControlRig.LeftWristEffector[3];
        createNode transform -name unrelated;
        connectAttr unrelated.message Probe_Ctrl_LeftHandEffector.auxiliaries[8];
        hikCleanupAuxPivots("sibling");"#,
    );
    expect(
        &mut core,
        "objExists Probe_Ctrl_LeftHandEffector;",
        json!(true),
    );
    mel(
        &mut core,
        "connectAttr sibling.message Probe_Ctrl_LeftHandEffector.auxiliaries[3];",
    );
    mel(&mut core, r#"hikCleanupAuxPivots("probeAux");"#);
    expect(
        &mut core,
        "objExists Probe_Ctrl_LeftHandEffector;",
        json!(false),
    );
    for node in ["probeAux", "sibling", "unrelated"] {
        expect(&mut core, &format!("objExists {node};"), json!(true));
    }
    mel(&mut core, "undo;");
    mel(
        &mut core,
        r#"hikCleanupAuxPivots("Probe_Ctrl_LeftHandEffector");"#,
    );
    expect(&mut core, "objExists probeAux;", json!(false));
    expect(&mut core, "objExists sibling;", json!(false));
    expect(&mut core, "objExists unrelated;", json!(true));
    expect(
        &mut core,
        "objExists Probe_Ctrl_LeftHandEffector;",
        json!(true),
    );

    mel(
        &mut core,
        "xform -worldSpace -translation 600 300 250 Probe_Ctrl_LeftHandEffector;",
    );
    let solved = mel(
        &mut core,
        "xform -query -worldSpace -translation Probe_LeftHand;",
    );
    mel(
        &mut core,
        r#"hikManipStart(1, 0); hikManipStop(); hikSetKeyframeCB(); hikSyncControlRig("Probe_ControlRig");"#,
    );
    let synced = mel(
        &mut core,
        "xform -query -worldSpace -translation Probe_Ctrl_LeftHandEffector;",
    );
    for (expected, actual) in solved
        .as_array()
        .unwrap()
        .iter()
        .zip(synced.as_array().unwrap())
    {
        assert!(
            (expected.as_f64().unwrap() - actual.as_f64().unwrap()).abs() < 1e-5,
            "{solved} != {synced}"
        );
    }

    let scene =
        std::env::temp_dir().join(format!("aztek-hik-control-rig-{}.ma", std::process::id()));
    // MEL treats a backslash as an escape; give it the path in the form every platform accepts.
    let scene_mel = scene.to_string_lossy().replace('\\', "/");
    mel(
        &mut core,
        &format!(
            r#"file -rename "{}"; file -save -type "mayaAscii"; file -force -open "{}";"#,
            scene_mel, scene_mel
        ),
    );
    std::fs::remove_file(scene).unwrap();
    expect(
        &mut core,
        r#"hikGetControlRig("Probe");"#,
        json!("Probe_ControlRig"),
    );
    expect(
        &mut core,
        r#"hikGetIKEffectorNode("Probe", 3);"#,
        ik[2].clone(),
    );
    mel(
        &mut core,
        "rename Probe_Ctrl_LeftHandEffector wristControl;",
    );
    expect(
        &mut core,
        r#"hikGetIKEffectorNode("Probe", 3);"#,
        json!("wristControl"),
    );
    expect(
        &mut core,
        r#"hikGetFKWriterAndSolverNode("Probe_ControlRig");"#,
        json!(["HIKState2FK1", "HIKSolverNode1"]),
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!("HIKState2Effector1"),
    );
    mel(&mut core, "hikDeleteControlRig Probe;");
    expect(&mut core, r#"hikGetControlRig("Probe");"#, json!(""));
    for node in [
        "HIKState2FK1",
        "HIKState2Effector1",
        "HIKEffectorFromCharacter1",
        "HIKFK2State1",
    ] {
        expect(&mut core, &format!("objExists {node};"), json!(false));
    }
    mel(&mut core, "undo;");
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!("HIKState2Effector1"),
    );
}

#[test]
fn key_events_obey_scope_without_changing_selection() {
    let mut core = Core::new();
    mel(&mut core, "source hikControlRigUtils; hikCreateSkeleton -name Actor -character true; hikCreateControlRig Actor;");
    let wrist = "Actor_Ctrl_LeftHandEffector";
    mel(&mut core, &format!("select -r {wrist};"));
    for mode in [3, 2, 1] {
        mel(
            &mut core,
            &format!(
                "currentTime {mode}; optionVar -intValue keyFullBody {mode}; hikSetKeyframeCB();"
            ),
        );
        let curves = mel(
            &mut core,
            &format!("keyframe -query -keyframeCount -time {mode} {wrist}.tx;"),
        );
        assert_eq!(curves, json!(0));
        core.exec("setKeyframe", json!({})).unwrap();
        for (plug, keyed) in [
            ("LeftHandEffector.tx", true),
            ("LeftHandEffector.sx", false),
            ("RightAnkleEffector.tx", mode == 1),
            ("Head.rx", mode == 1),
            ("Head.tx", false),
        ] {
            let count = mel(
                &mut core,
                &format!("keyframe -query -keyframeCount -time {mode} Actor_Ctrl_{plug};"),
            );
            assert_eq!(count, json!(i32::from(keyed)), "mode {mode}, {plug}");
        }
        expect(&mut core, "ls -selection;", json!([wrist]));
    }
}

#[test]
fn sync_uses_writer_pose_and_body_mask() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"source hikControlRigUtils;
        hikCreateSkeleton -name Actor -character true; hikCreateControlRig Actor;
        createNode hikIKEffector -name headTarget;
        connectAttr headTarget.ch Actor_ControlRig.HeadEffector[0];
        connectAttr HIKState2Effector1.HeadEffectorGXM[0] headTarget.agx;
        createNode hikFKJoint -name fl;
        connectAttr fl.ch Actor_ControlRig.LeftArm;
        connectAttr HIKState2FK1.LeftArmGX fl.agx;
        select -r Actor_Ctrl_LeftHandEffector;
        setAttr fl.ry 83; setAttr headTarget.tx 1000;
        optionVar -intValue keyFullBody 3; hikManipStart(1,0); hikManipStop();"#,
    );
    expect(&mut core, "getAttr fl.ry;", json!(83.0));
    expect(&mut core, "getAttr headTarget.tx;", json!(1000.0));
    mel(
        &mut core,
        "optionVar -intValue keyFullBody 2; hikManipStart(0,0);",
    );
    let ry = mel(&mut core, "getAttr fl.ry;").as_f64().unwrap();
    assert!(ry.abs() < 0.1, "left arm rotation {ry}");
    expect(&mut core, "getAttr headTarget.tx;", json!(1000.0));
    mel(
        &mut core,
        "optionVar -intValue keyFullBody 1; hikManipStop();",
    );
    let head = mel(&mut core, "xform -q -ws -translation Actor_Head;");
    expect(&mut core, "xform -q -ws -translation headTarget;", head);
    mel(
        &mut core,
        "setKeyframe -time 0 -value 1000 headTarget.tx; currentTime 5; autoKeyframe -state true;",
    );
    mel(&mut core, r#"hikSyncControlRig("Actor_ControlRig");"#);
    expect(&mut core, "getAttr headTarget.tx;", json!(0.0));
    expect(
        &mut core,
        "keyframe -q -keyframeCount headTarget.tx;",
        json!(1),
    );
    mel(&mut core, "currentTime 6;");
    expect(&mut core, "getAttr headTarget.tx;", json!(1000.0));
}

#[test]
fn unassigned_effector_pivots_follow_message_links() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"source hikControlRigUtils;
        createNode hikIKEffector -name Base; createNode hikIKEffector -name Aux;
        createNode hikIKEffector -name Elsewhere;
        connectAttr Aux.message Base.aux[4]; hikCleanupAuxPivots("Aux");"#,
    );
    expect(&mut core, "objExists Base;", json!(false));
    expect(&mut core, "objExists Aux;", json!(true));
    mel(&mut core, r#"undo; hikCleanupAuxPivots("Base");"#);
    expect(&mut core, "objExists Base;", json!(true));
    expect(&mut core, "objExists Aux;", json!(false));
    expect(&mut core, "objExists Elsewhere;", json!(true));
}
