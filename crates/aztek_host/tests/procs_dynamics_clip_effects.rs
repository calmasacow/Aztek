//! The dynamics clip effects: the effect names, their option defaults, the command each one builds and the dispatch
//! that runs it, as performDynamicsClipEffects.mel defines them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or("").to_string()
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/perform_dynamics_clip_effects.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    for name in [
        "createClipEffectsOptions",
        "dynExecuteDeleteSurfaceFlowCommand",
        "dynExecuteFireCommand",
        "dynExecuteFireworksCommand",
        "dynExecuteFlowCommand",
        "dynExecuteLightningCommand",
        "dynExecuteMeltCommand",
        "dynExecuteShatterCommand",
        "dynExecuteSmokeCommand",
        "dynExecuteSurfaceFlowCommand",
        "isValidClipEffect",
        "performDynamicsClipEffects",
        "selectionListOk",
        "setCrackShatterCmdString",
        "setDeleteSurfaceFlowCmdString",
        "setFireCmdString",
        "setFireworksCmdString",
        "setFlowCmdString",
        "setLightningCmdString",
        "setMeltCmdString",
        "setShatterCmdString",
        "setSmokeCmdString",
        "setSolidShatterCmdString",
        "setSurfaceFlowCmdString",
        "setSurfaceShatterCmdString",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_effects_are_known_by_key_and_label() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    for name in [
        "shatter",
        "Surface Shatter",
        "solid_shatter",
        "Crack Shatter",
        "fire",
        "Fireworks",
        "smoke",
        "lightning",
        "melt",
        "flow",
        "surface-flow",
        "Delete Surface Flow",
    ] {
        assert_eq!(
            ok(&mut c, &format!("isValidClipEffect(\"{name}\");")),
            json!(1),
            "{name}"
        );
    }
    assert_eq!(ok(&mut c, "isValidClipEffect(\"nonsense\");"), json!(0));
}

#[test]
fn the_selection_gate_needs_something_selected() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "selectionListOk(\"fire\");"), json!(0));
    ok(&mut c, "polyCube -n clipCube;");
    assert_eq!(ok(&mut c, "selectionListOk(\"fire\");"), json!(1));
    assert_eq!(ok(&mut c, "selectionListOk(\"nonsense\");"), json!(0));
}

#[test]
fn each_effect_builds_its_command_from_the_options() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");

    assert!(text(&mut c, "setShatterCmdString();").starts_with("shatter "));
    assert!(text(&mut c, "setSurfaceShatterCmdString();").starts_with("surfaceShatter "));
    assert!(text(&mut c, "setSolidShatterCmdString();").starts_with("solidShatter "));
    assert!(text(&mut c, "setCrackShatterCmdString();").starts_with("crackShatter "));
    assert!(text(&mut c, "setFireCmdString();").starts_with("fireEffect "));
    assert!(text(&mut c, "setFireworksCmdString();").starts_with("fireworks "));
    assert!(text(&mut c, "setSmokeCmdString();").starts_with("spriteSmoke "));
    assert!(text(&mut c, "setLightningCmdString();").starts_with("lightning "));
    assert!(text(&mut c, "setMeltCmdString();").starts_with("melt "));
    assert!(text(&mut c, "setFlowCmdString();").starts_with("performFlow "));
    assert!(text(&mut c, "setSurfaceFlowCmdString();").starts_with("flowAlongSurface "));
    assert!(text(&mut c, "setDeleteSurfaceFlowCmdString();").starts_with("deleteSurfaceFlows "));

    ok(&mut c, "optionVar -stringValue dynClipShatterName \"myShatter\"; optionVar -intValue dynClipShatterShards 7;");
    let shatter = text(&mut c, "setShatterCmdString();");
    assert!(
        shatter.contains("myShatter") && shatter.contains(" 7 "),
        "{shatter}"
    );

    ok(&mut c, "optionVar -stringValue dynClipFireName \"myFire\"; optionVar -stringValue dynClipFireEmitterType \"directional\";");
    let fire = text(&mut c, "setFireCmdString();");
    assert!(
        fire.contains("myFire") && fire.contains("directional"),
        "{fire}"
    );

    ok(&mut c, "optionVar -stringValue dynClipSurfaceFlowName \"myFlow\"; optionVar -stringValue dynClipSurfaceFlowObject \"surface1\";");
    let flow = text(&mut c, "setSurfaceFlowCmdString();");
    assert!(
        flow.contains("myFlow") && flow.contains("surface1"),
        "{flow}"
    );

    ok(&mut c, "optionVar -intValue dynClipFlowAction 3;");
    assert_eq!(text(&mut c, "setFlowCmdString();"), "performFlow 3");

    ok(&mut c, "optionVar -intValue dynClipDeleteSurfaceFlowFlow 0; optionVar -intValue dynClipDeleteSurfaceFlowParticle 1;");
    assert_eq!(
        text(&mut c, "setDeleteSurfaceFlowCmdString();"),
        "deleteSurfaceFlows 0 1"
    );

    ok(&mut c, "optionVar -intValue dynClipLightningSegments 14;");
    assert!(
        text(&mut c, "setLightningCmdString();").contains(" 14 "),
        "lightning segment count"
    );
}

#[test]
fn the_options_window_is_made_for_a_known_effect() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    assert_eq!(ok(&mut c, "createClipEffectsOptions(\"fire\");"), json!(1));
    assert_eq!(
        ok(&mut c, "window -exists dynClipEffectsOptionsWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window dynClipEffectsOptionsWindow;");
    assert_eq!(
        ok(&mut c, "createClipEffectsOptions(\"nonsense\");"),
        json!(0)
    );
}

#[test]
fn the_menu_entry_opens_the_options_or_runs_on_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    ok(&mut c, "polyCube -n clipTarget;");
    assert_eq!(text(&mut c, "performDynamicsClipEffects(\"fire\", 1);"), "");
    assert_eq!(
        ok(&mut c, "window -exists dynClipEffectsOptionsWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window dynClipEffectsOptionsWindow;");

    let command = text(&mut c, "performDynamicsClipEffects(\"fire\", 0);");
    assert!(command.starts_with("fireEffect "), "{command}");
    assert_eq!(
        text(&mut c, "performDynamicsClipEffects(\"nonsense\", 0);"),
        ""
    );
}

#[test]
fn every_execute_procedure_dispatches_an_existing_command() {
    let mut c = Core::new();
    ok(&mut c, "source performDynamicsClipEffects;");
    for (n, exec) in [
        ("clipShatter", "dynExecuteShatterCommand"),
        ("clipFire", "dynExecuteFireCommand"),
        ("clipFireworks", "dynExecuteFireworksCommand"),
        ("clipSmoke", "dynExecuteSmokeCommand"),
        ("clipLightning", "dynExecuteLightningCommand"),
        ("clipMelt", "dynExecuteMeltCommand"),
        ("clipFlow", "dynExecuteFlowCommand"),
        ("clipSurfaceFlow", "dynExecuteSurfaceFlowCommand"),
        ("clipDeleteFlow", "dynExecuteDeleteSurfaceFlowCommand"),
    ] {
        ok(&mut c, &format!("{exec}(\"polyCube -n {n}\");"));
        assert_eq!(
            ok(&mut c, &format!("objExists {n};")),
            json!(true),
            "{exec}"
        );
    }
}
