//! The character-level helpers: the state nodes around a definition, the animation layer, enabling, the world-space
//! state, renaming and deletion.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn bool(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .unwrap_or_else(|| panic!("{src} is not an array"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(
        &mut c,
        "source hikGlobalUtils; source hikControlRigUtils; source hikCharacterControlsUtils;",
    );
    c
}

fn rig(c: &mut Core) {
    ok(c, "string $made[] = `hikCreateSkeleton -name Probe -character true`; hikCreateControlRig Probe;");
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"hikCharacterControlsUtils.mel") {
            assert_eq!(
                int(&mut c, &format!("exists {};", fields[0])),
                1,
                "{}",
                fields[0]
            );
        }
    }
}

#[test]
fn state_lookups_and_the_layer() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    rig(&mut c);

    assert_eq!(
        text(&mut c, "hikGetSolverNodeFromCharacter(\"Probe\");"),
        "HIKSolverNode1"
    );
    let ik = strings(&mut c, "hikGetRigIkNodes(\"Probe\");");
    assert_eq!(ik.len(), 4, "{ik:?}");
    assert!(
        ik.iter().any(|n| n == "Probe_Ctrl_LeftHandEffector"),
        "{ik:?}"
    );
    assert_eq!(
        text(&mut c, "hikGetProperty2StateFromCharacter(\"Probe\");"),
        "HIKproperties1"
    );
    assert_eq!(
        text(&mut c, "hikGetFK2StateFromCharacter(\"Probe\");"),
        "HIKFK2State1"
    );
    assert_eq!(
        text(&mut c, "hikGetPinning2StateFromCharacter(\"Probe\");"),
        ""
    );
    assert_eq!(text(&mut c, "hikGetEff2StateFromCharacter(\"Probe\");"), "");
    assert_eq!(
        strings(&mut c, "hikGetState2SKFromCharacter(\"Probe\");"),
        Vec::<String>::new()
    );
    assert_eq!(
        text(&mut c, "hikGetProperty2StateFromCharacter(\"Nobody\");"),
        ""
    );
    assert_eq!(
        strings(&mut c, "hikGetRigIkNodes(\"Nobody\");"),
        Vec::<String>::new()
    );

    ok(&mut c, "hikAddCharacterToLayer(\"Probe\", \"\", 1);");
    let attrs = strings(&mut c, "animLayer -query -attribute \"Probe_Layer\";");
    assert!(
        attrs.iter().any(|a| a == "Probe_Ctrl_Hips.translateX"),
        "{attrs:?}"
    );
    assert!(
        attrs.iter().any(|a| a == "Probe_Ctrl_Hips.rotateX"),
        "{attrs:?}"
    );
    assert!(
        attrs
            .iter()
            .any(|a| a == "Probe_Ctrl_LeftHandEffector.translateZ"),
        "{attrs:?}"
    );
    assert!(
        !attrs.iter().any(|a| a == "Probe_Ctrl_Spine.translateX"),
        "{attrs:?}"
    );
    assert_eq!(
        int(&mut c, "getAttr \"Probe_Layer.rotationAccumulationMode\";"),
        1
    );
    assert_eq!(int(&mut c, "hikIsBaseAnimationLayer(\"Probe_Layer\");"), 1);
    assert_eq!(
        int(&mut c, "hikIsBaseAnimationLayer(\"BaseAnimation\");"),
        0
    );

    // A second call to the same layer does not make another one.
    ok(
        &mut c,
        "hikAddCharacterToLayer(\"Probe\", \"Probe_Layer\", 0);",
    );
    assert_eq!(
        strings(&mut c, "animLayer -query -children \"BaseAnimation\";"),
        vec!["Probe_Layer".to_string()]
    );
}

#[test]
fn enable_world_state_and_rename() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    rig(&mut c);
    ok(
        &mut c,
        "string $src[] = `hikCreateSkeleton -name Src -character true`; hikSetSource Probe Src;",
    );
    assert_eq!(int(&mut c, "hikIsCharacterEnabled(\"Probe\");"), 1);
    ok(&mut c, "hikEnableCharacter Probe 0;");
    assert_eq!(int(&mut c, "hikIsCharacterEnabled(\"Probe\");"), 0);
    ok(&mut c, "hikEnableCharacter Probe 1;");
    assert_eq!(int(&mut c, "hikIsCharacterEnabled(\"Probe\");"), 1);

    let world = text(&mut c, "hikGetStateToGlobalSk(\"Probe\", 1);");
    assert_eq!(
        text(&mut c, &format!("nodeType \"{world}\";")),
        "HIKState2GlobalSK"
    );
    assert_eq!(text(&mut c, "hikGetStateToGlobalSk(\"Probe\", 0);"), world);
    assert_eq!(text(&mut c, "hikGetStateToGlobalSk(\"Probe\", 1);"), world);
    assert_eq!(text(&mut c, "hikGetStateToGlobalSk(\"Nobody\", 0);"), "");

    ok(
        &mut c,
        "rename Probe Hero; hikRenameConnectedNodes(\"Hero\", \"Probe\");",
    );
    assert_eq!(bool(&mut c, "objExists \"Hero_Hips\";"), true);
    assert_eq!(bool(&mut c, "objExists \"Probe_Hips\";"), false);
    assert_eq!(bool(&mut c, "objExists \"Hero_Ctrl_Hips\";"), true);
    assert_eq!(bool(&mut c, "objExists \"Hero_ControlRig\";"), true);
    ok(
        &mut c,
        "hikBindEffectors2PropState(\"Hero_ControlRig\", \"HIKproperties1\");",
    );
}

#[test]
fn connections_and_deletion() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    rig(&mut c);

    let fk = text(&mut c, "hikGetFK2StateFromCharacter(\"Probe\");");
    ok(&mut c, "string $dst[] = `createNode HIKState2FK`;");
    ok(
        &mut c,
        &format!("hikConnectCharacterStateObject(\"{fk}\", $dst[0]);"),
    );
    assert_eq!(
        bool(
            &mut c,
            &format!(
                "isConnected \"{fk}.OutputCharacterState\" ($dst[0] + \".InputCharacterState\");"
            )
        ),
        true
    );

    ok(&mut c, "string $eff[] = `createNode HIKEffectorFromCharacter`; string $state[] = `createNode HIKState2Effector`;");
    ok(&mut c, "hikConnectEffectorStateObject($eff[0], $state[0]);");
    assert_eq!(
        bool(&mut c, "isConnected ($eff[0] + \".OutputEffectorState\") ($state[0] + \".InputEffectorState\");"),
        true
    );

    ok(&mut c, "hikSetCurrentCharacter Probe;");
    ok(&mut c, "hikDeleteCharacter(\"Probe\");");
    assert_eq!(bool(&mut c, "objExists \"Probe\";"), false);
    assert_eq!(bool(&mut c, "objExists \"Probe_Ctrl_Hips\";"), false);
    assert_eq!(bool(&mut c, "objExists \"HIKSolverNode1\";"), false);
    assert_eq!(text(&mut c, "hikGetCurrentCharacter();"), "");
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/hik_character_controls_utils.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
