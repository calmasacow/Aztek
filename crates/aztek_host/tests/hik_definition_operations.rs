use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn empty_definition_stays_unlocked() {
    let mut core = Core::new();
    mel(&mut core, "hikCreateDefinition;");
    assert_eq!(
        mel(&mut core, r#"hikCheckDefinitionLocked("Character1");"#),
        json!(0)
    );
}

#[test]
fn definition_reset_restores_builtin_values_and_preserves_custom_attributes() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"
        hikCreateDefinition;
        string $properties[] = `listConnections -source true -destination false -type HIKProperty2State "Character1.propertyState"`;
        string $pull = $properties[0] + ".CtrlPullLeftFoot";
        setAttr $pull 0.4;
        addAttr -longName custom -attributeType double -defaultValue 12 $properties[0];
        string $custom = $properties[0] + ".custom";
        setAttr $custom 99;
        hikResetDefinition;
    "#,
    );
    assert_eq!(mel(&mut core, "getAttr $pull;"), json!(1.0));
    assert_eq!(mel(&mut core, "getAttr $custom;"), json!(99.0));
    mel(&mut core, "undo;");
    assert_eq!(mel(&mut core, "getAttr $pull;"), json!(0.4));
}

#[test]
fn post_characterisation_restores_missing_properties_and_reuses_the_solver() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"
        createNode -name Actor HIKCharacterNode;
        hikPostCharacterisationStep("Actor");
        hikPostCharacterisationStep("Actor");
    "#,
    );
    assert_eq!(
        mel(
            &mut core,
            r#"size(`listConnections -source true -destination false -type HIKProperty2State "Actor.propertyState"`);"#
        ),
        json!(1)
    );
    assert_eq!(
        mel(&mut core, r#"size(`ls -type HIKSolverNode`);"#),
        json!(1)
    );
}

#[test]
fn name_matching_uses_the_selected_joint_hierarchy() {
    let mut core = Core::new();
    mel(
        &mut core,
        "hikCreateDefinition; select -clear; joint -name Hips; hikNameMatching;",
    );
    assert_eq!(
        mel(&mut core, r#"hikGetSkNode "Character1" "Hips";"#),
        json!("Hips")
    );
}
