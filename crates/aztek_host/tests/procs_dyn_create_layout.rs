//! The Dynamics option-box layouts: every form builder, its field and option callbacks, the instancer list helpers and
//! the entry point that picks the layout.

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
            (f.len() >= 4 && f[3] == "dynCreateLayout.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source dynCreateLayout;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn every_layout_builds_its_controls() {
    let mut c = Core::new();
    ok(&mut c, "source dynCreateLayout;");
    for (kind, control) in [
        ("Air", "airMagnitude"),
        ("Collision", "collisionFriction"),
        ("Constrain", "constrainTypesOM"),
        ("Drag", "dragMagnitude"),
        ("Emitter", "emitterTypesOM"),
        ("nEmitter", "emitterRate"),
        ("Goal", "goalWeight"),
        ("Gravity", "gravityMagnitude"),
        ("Newton", "newtonMagnitude"),
        ("NSoft", "softCreationOption"),
        ("ParticleInstancer", "PIparticleObjectOM"),
        ("ParticleRenderCache", "cacheDirectoryField"),
        ("Radial", "radialMagnitude"),
        ("Rigid", "rigidMass"),
        ("Soft", "softGoal"),
        ("Spring", "springStiffness"),
        ("Turbulence", "turbulenceMagnitude"),
        ("Uniform", "uniformMagnitude"),
        ("VolumeAxis", "volumeAxisMagnitude"),
        ("Vortex", "vortexMagnitude"),
    ] {
        let parent = format!("dynTestLayout_{kind}");
        ok(
            &mut c,
            &format!("window dynTestWin_{kind}; columnLayout {parent};"),
        );
        ok(
            &mut c,
            &format!("dynCreateLayout(\"{parent}\", \"{kind}\", 1);"),
        );
        assert_eq!(
            ok(&mut c, &format!("control -exists {control};")),
            json!(true),
            "{kind}"
        );
    }
}

#[test]
fn the_field_and_option_callbacks_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source dynCreateLayout;");
    ok(&mut c, "window dynCbWin; columnLayout dynCbLayout;");
    ok(&mut c, "dynCreateLayout(\"dynCbLayout\", \"Air\", 1);");
    ok(&mut c, "dynAirEnableSpreadCB(1); dynAirPresetsCB(2);");
    assert_eq!(ok(&mut c, "optionVar -query airEnableSpread;"), json!(1));
    ok(&mut c, "dynCreateLayout(\"dynCbLayout\", \"Emitter\", 1);");
    ok(
        &mut c,
        "dynEmitterOptionChoice(\"dynCbLayout\"); dynEmitterCycleOptionChoice(\"dynCbLayout\");",
    );
    ok(&mut c, "emitterMaxDistCB(); emitterMinDistCB();");
    ok(&mut c, "dynCreateLayout(\"dynCbLayout\", \"Rigid\", 1);");
    ok(
        &mut c,
        "dynRigidPositionCB(1); dynRigidOrientCB(1); dynRigidComCB(1);",
    );
    assert_eq!(ok(&mut c, "optionVar -query rigidPosCBox;"), json!(1));
    ok(
        &mut c,
        "dynCreateLayout(\"dynCbLayout\", \"Constrain\", 1);",
    );
    ok(&mut c, "dynConstraintPositionCB(1); dynConstraintOrientationCB(1); dynConstraintTypeCB(); dynConstraintEnableInterpenetrate(1); dynConstraintEnableSpring(1); dynConstrainSpringRestLengthCB(1);");
    ok(&mut c, "dynCreateLayout(\"dynCbLayout\", \"Spring\", 1);");
    ok(&mut c, "springAddCB(1); springUseRestLengthPSCB(1); springUseStiffnessPSCB(1); springUseDampingPSCB(1);");
    ok(
        &mut c,
        "dynSpringOptionChoiceCB(\"dynCbLayout\"); springMinDistCB(); springMaxDistCB();",
    );
    ok(&mut c, "dynCreateLayout(\"dynCbLayout\", \"Soft\", 1);");
    ok(&mut c, "softGoalCB(1); softCBoxCB();");
    ok(
        &mut c,
        "dynCreateLayout(\"dynCbLayout\", \"VolumeAxis\", 1);",
    );
    ok(&mut c, "dynVolumeFieldShapeOptionChoice(\"dynCbLayout\", \"emitter\"); setDimmingForVolumeEmitterAttributes(\"dynCbLayout\");");
}

#[test]
fn the_instancer_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source dynCreateLayout;");
    ok(&mut c, "window dynInstWin; columnLayout dynInstLayout;");
    ok(
        &mut c,
        "dynCreateLayout(\"dynInstLayout\", \"ParticleInstancer\", 1);",
    );
    ok(
        &mut c,
        "polyCube -n instA; polyCube -n instB; select -r instA instB;",
    );
    ok(
        &mut c,
        "PIcreateParticleObjectList(); PIcreateSelectedObjectList();",
    );
    ok(
        &mut c,
        "__INST_OBJ_LIST_setItemList({\"a\", \"b\", \"c\"});",
    );
    ok(&mut c, "__INST_OBJ_LIST_addItemsFromList({\"d\"});");
    ok(&mut c, "__INST_OBJ_LIST_addItemsFromSelectionList();");
    ok(&mut c, "__INST_OBJ_LIST_fillItemList();");
    ok(&mut c, "__INST_OBJ_LIST_moveSelectedItemsUp();");
    ok(&mut c, "__INST_OBJ_LIST_moveSelectedItemsDown();");
    ok(&mut c, "__INST_OBJ_LIST_removeSelectedItems();");
    ok(
        &mut c,
        "PIcreateDynamicAttrOptionMenus(); PIeditDynamicAttrOptionMenus();",
    );
    ok(&mut c, "PIupdateDynamicAttributeOptionVar(\"positionOM\"); PIparticleOptionChanged(\"dynInstLayout\");");
    ok(&mut c, "PIwatchCycleOption();");
    assert_eq!(ok(&mut c, "getSelectedParticle();"), json!(""));
    assert_eq!(
        ok(&mut c, "instancerOptionsValues_uiToMel(\"None\");"),
        json!("none")
    );
    assert_eq!(
        ok(&mut c, "instancerOptionsValues_melToUI(\"none\");"),
        json!("None")
    );
}
