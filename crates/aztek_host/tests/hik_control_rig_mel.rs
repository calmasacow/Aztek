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
        json!([]),
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!(""),
    );
    mel(
        &mut core,
        r#"createNode HIKState2FK -name probeWriter;
        connectAttr HIKSolverNode1.OutputCharacterState probeWriter.InputCharacterState;
        addAttr -longName alternateGX -dataType matrix Probe_Ctrl_Hips;
        addAttr -longName HipsGX -dataType matrix probeWriter;
        connectAttr probeWriter.HipsGX Probe_Ctrl_Hips.alternateGX;"#,
    );
    expect(
        &mut core,
        r#"hikGetSolverFromNode("probeWriter");"#,
        solver.clone(),
    );
    expect(
        &mut core,
        r#"hikGetFKWriterAndSolverNode("Probe_ControlRig");"#,
        json!(["probeWriter", "HIKSolverNode1"]),
    );
    mel(
        &mut core,
        r#"createNode HIKState2Effector -name probeEffectorWriter;
        addAttr -longName alternateGX -dataType matrix Probe_Ctrl_LeftHandEffector;
        addAttr -longName LeftWristEffectorGXM -dataType matrix probeEffectorWriter;
        connectAttr probeEffectorWriter.LeftWristEffectorGXM Probe_Ctrl_LeftHandEffector.alternateGX;
        createNode transform -name probeAux;
        addAttr -longName ControlSet -attributeType message probeAux;
        addAttr -longName auxEffector -attributeType bool -defaultValue true probeAux;
        addAttr -longName auxiliaries -attributeType message -multi Probe_Ctrl_LeftHandEffector;
        connectAttr probeAux.ControlSet Probe_ControlRig.LeftWristEffector[2];
        connectAttr probeAux.message Probe_Ctrl_LeftHandEffector.auxiliaries[2];"#,
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!(""),
    );
    mel(
        &mut core,
        "connectAttr HIKSolverNode1.OutputCharacterState probeEffectorWriter.InputCharacterState;",
    );
    expect(
        &mut core,
        r#"hikGetIKWriter("Probe_ControlRig");"#,
        json!("probeEffectorWriter"),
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
        r#"hikCleanupAuxPivots("Probe_Ctrl_LeftHandEffector");"#,
    );
    expect(&mut core, "objExists probeAux;", json!(false));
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
    mel(
        &mut core,
        &format!(
            r#"file -rename "{}"; file -save -type "mayaAscii"; file -force -open "{}";"#,
            scene.display(),
            scene.display()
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
    mel(&mut core, "hikDeleteControlRig Probe;");
    expect(&mut core, r#"hikGetControlRig("Probe");"#, json!(""));
}
