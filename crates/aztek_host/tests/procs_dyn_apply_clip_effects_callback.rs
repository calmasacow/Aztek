//! The Apply callbacks of the dynamics clip effects: each one keeps the effect's options and runs only when asked.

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
            (f.len() >= 4 && f[3] == "dynApplyClipEffectsCallback.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn source_all(c: &mut Core) {
    ok(c, "source performDynamicsClipEffects; source dynSetClipEffectsOptionVars; source dynApplyClipEffectsCallback;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    source_all(&mut c);
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_callback_without_execute_only_sets_the_options() {
    let mut c = Core::new();
    source_all(&mut c);
    ok(&mut c, "applyShatterCallback(\"\", 0); applyFireCallback(\"\", 0); applyFireworksCallback(\"\", 0); applySmokeCallback(\"\", 0); applyLightningCallback(\"\", 0); applyMeltCallback(\"\", 0); applyFlowCallback(\"\", 0); applySurfaceFlowCallback(\"\", 0); applyDeleteSurfaceFlowCallback(\"\", 0);");
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipShatterShards;"),
        json!(10)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipFireEmitterType;"),
        json!("omni")
    );
    assert_eq!(
        ok(
            &mut c,
            "optionVar -query dynClipSurfaceFlowControlResolution;"
        ),
        json!(20)
    );
}

#[test]
fn the_dispatch_reaches_every_effect() {
    let mut c = Core::new();
    source_all(&mut c);
    for effect in [
        "shatter",
        "crackshatter",
        "solidshatter",
        "surfaceshatter",
        "fire",
        "fireworks",
        "smoke",
        "lightning",
        "melt",
        "flow",
        "surfaceflow",
        "deletesurfaceflow",
    ] {
        ok(
            &mut c,
            &format!("dynApplyClipEffectsCallback(\"{effect}\", \"\", 0);"),
        );
    }
    ok(&mut c, "applyCrackShatterCallback(\"\"); applySolidShatterCallback(\"\"); applySurfaceShatterCallback(\"\");");
}

#[test]
fn an_executed_effect_does_not_leave_the_scene_half_made() {
    let mut c = Core::new();
    source_all(&mut c);
    ok(&mut c, "polyCube -n effectBox; select -r effectBox;");
    ok(&mut c, "dynApplyClipEffectsCallback(\"shatter\", \"\", 1);");
    assert_eq!(ok(&mut c, "objExists effectBox;"), json!(true));
}
