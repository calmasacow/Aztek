//! Humanoid IK rig display: the rig looks and colours, the skeleton, FK, IK and auxiliary visibility, and the
//! input-source switch.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rig(c: &mut Core) {
    ok(
        c,
        "source hikGlobalUtils; source hikControlRigUtils; source hikCharacterControlsUtils; source hikSkeletonUtils; \
         source hikRigCreationUtils; source hikRigDisplayUtils; \
         hikCreateSkeleton -name Rig -character true; hikSetCurrentCharacter(\"Rig\"); hikCreateControlRig(\"Rig\");",
    );
}

#[test]
fn styles_and_looks() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(
        ok(&mut c, "getRigStyleColorRGB(\"red\");"),
        json!([1.0, 0.25, 0.25])
    );
    assert_eq!(
        ok(&mut c, "getRigStyleColorRGB(\"blue\");"),
        json!([0.25, 0.25, 1.0])
    );
    assert_eq!(ok(&mut c, "hikGetRigStyleName(0);"), json!("Wire"));
    assert_eq!(ok(&mut c, "hikGetRigStyleName(1);"), json!("Stick"));
    assert_eq!(ok(&mut c, "hikGetRigStyleName(2);"), json!("Box"));
    assert_eq!(ok(&mut c, "hikGetRigStyleName(9);"), json!("Invalid"));
    ok(&mut c, "hikSetLastSelectedRigStyle(2);");
    assert_eq!(ok(&mut c, "hikGetLastSelectedRigStyle();"), json!(2));
    ok(&mut c, "hikSetRigFkLookAndFeel(\"Rig\", \"Stick\"); hikSetRigIkLookAndFeel(\"Rig\", \"Stick\"); hikSetRigLookAndFeel(\"Rig\", 1);");
    assert_eq!(ok(&mut c, "hikGetLastSelectedRigStyle();"), json!(1));
    assert_eq!(
        ok(&mut c, "attributeExists \"look\" \"Rig_Ctrl_Hips\";"),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "attributeExists \"look\" (hikGetIKEffectorNode(\"Rig\", 1));"
        ),
        json!(1)
    );
}

#[test]
fn visibility() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(ok(&mut c, "hikIsRigFKVisible(\"Rig\");"), json!(1));
    ok(&mut c, "hikShowHideRigFkNodes(\"Rig\", 0);");
    assert_eq!(ok(&mut c, "hikIsRigFKVisible(\"Rig\");"), json!(0));
    ok(&mut c, "hikShowHideRigFkNodes(\"Rig\", 1);");
    assert_eq!(ok(&mut c, "hikIsRigFKVisible(\"Rig\");"), json!(1));

    assert_eq!(ok(&mut c, "hikIsRigIKVisible(\"Rig\");"), json!(1));
    ok(&mut c, "hikShowHideRigIKNodes(\"Rig\", 0);");
    assert_eq!(ok(&mut c, "hikIsRigIKVisible(\"Rig\");"), json!(0));
    ok(&mut c, "hikShowHideRigIKNodes(\"Rig\", 1);");
    assert_eq!(ok(&mut c, "hikIsRigIKVisible(\"Rig\");"), json!(1));

    assert_eq!(
        ok(&mut c, "hikIsCharacterSkeletonVisible(\"Rig\");"),
        json!(1)
    );
    ok(&mut c, "hikShowHideSkeletonNodes(\"Rig\", 0);");
    assert_eq!(
        ok(&mut c, "hikIsCharacterSkeletonVisible(\"Rig\");"),
        json!(0)
    );
    ok(&mut c, "hikShowHideSkeletonNodes(\"Rig\", 1);");
    assert_eq!(
        ok(&mut c, "hikIsCharacterSkeletonVisible(\"Rig\");"),
        json!(1)
    );
}

#[test]
fn auxiliaries_and_input_switch() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);
    ok(
        &mut c,
        "hikAddIkToControlRig(\"Rig_ControlRig\", hikGetIKEffectorNode(\"Rig\", 1), 1, 0); \
         string $eff = hikGetIKEffectorNode(\"Rig\", 1); string $made[] = `duplicate $eff`; string $aux = $made[0]; \
         if (!`attributeExists \"auxEffector\" $aux`) addAttr -longName \"auxEffector\" -attributeType bool $aux; \
         setAttr ($aux + \".auxEffector\") 1; connectAttr -nextAvailable ($aux + \".ControlSet\") \"Rig_ControlRig.LeftAnkleEffector\";",
    );
    assert_eq!(
        ok(&mut c, "hikIsRigAuxiliaryNodesVisible(\"Rig\", 0);"),
        json!(1)
    );
    ok(&mut c, "hikShowHideRigAuxiliaryNodes(\"Rig\", 0, 0);");
    assert_eq!(
        ok(&mut c, "hikIsRigAuxiliaryNodesVisible(\"Rig\", 0);"),
        json!(0)
    );
    ok(&mut c, "hikShowHideRigAuxiliaryNodes(\"Rig\", 1, 0);");
    assert_eq!(
        ok(&mut c, "hikIsRigAuxiliaryNodesVisible(\"Rig\", 0);"),
        json!(1)
    );

    ok(
        &mut c,
        "optionVar -intValue hikInputType_Rig 1; hikShowHideSkOrRigOnSourceInput(\"Rig\");",
    );
    assert_eq!(
        ok(&mut c, "hikIsCharacterSkeletonVisible(\"Rig\");"),
        json!(0)
    );
    assert_eq!(ok(&mut c, "hikIsRigFKVisible(\"Rig\");"), json!(1));
    assert_eq!(ok(&mut c, "hikIsRigIKVisible(\"Rig\");"), json!(1));
    ok(
        &mut c,
        "optionVar -intValue hikInputType_Rig 0; hikShowHideSkOrRigOnSourceInput(\"Rig\");",
    );
    assert_eq!(
        ok(&mut c, "hikIsCharacterSkeletonVisible(\"Rig\");"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "hikIsRigFKVisible(\"Rig\");"), json!(0));
    assert_eq!(ok(&mut c, "hikIsRigIKVisible(\"Rig\");"), json!(0));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/hik_rig_display_utils.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
