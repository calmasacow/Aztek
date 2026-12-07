//! The option variables of the dynamics clip effects: factory defaults and the user's kept values.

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
            (f.len() >= 4 && f[3] == "dynSetClipEffectsOptionVars.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source dynSetClipEffectsOptionVars;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_factory_values_are_complete() {
    let mut c = Core::new();
    ok(&mut c, "source dynSetClipEffectsOptionVars;");
    ok(&mut c, "setShatterOptionVars(1); setSurfaceShatterOptionVars(1); setSolidShatterOptionVars(1); setCrackShatterOptionVars(1);");
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipShatterShards;"),
        json!(10)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipCrackShatterCount;"),
        json!(5)
    );
    ok(&mut c, "setFireOptionVars(1); setFireworksOptionVars(1); setSmokeOptionVars(1); setLightningOptionVars(1); setMeltOptionVars(1); setFlowOptionVars(1); setSurfaceFlowOptionVars(1); setDeleteSurfaceFlowOptionVars(1);");
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipSmokeRate;"),
        json!(30.0)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipLightningSegments;"),
        json!(10)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipDeleteSurfaceFlowFlow;"),
        json!(1)
    );
}

#[test]
fn a_user_value_survives_without_the_factory_flag() {
    let mut c = Core::new();
    ok(&mut c, "source dynSetClipEffectsOptionVars;");
    ok(&mut c, "dynSetClipEffectsOptionVars(\"fire\", 1); optionVar -stringValue dynClipFireObject \"torch\";");
    ok(&mut c, "dynSetClipEffectsOptionVars(\"fire\", 0);");
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipFireObject;"),
        json!("torch")
    );
    ok(&mut c, "dynSetClipEffectsOptionVars(\"fire\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query dynClipFireObject;"), json!(""));
}

#[test]
fn the_dispatch_covers_every_effect() {
    let mut c = Core::new();
    ok(&mut c, "source dynSetClipEffectsOptionVars;");
    for effect in [
        "shatter",
        "surfaceshatter",
        "solidshatter",
        "crackshatter",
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
            &format!("dynSetClipEffectsOptionVars(\"{effect}\", 1);"),
        );
    }
    assert_eq!(
        ok(&mut c, "optionVar -exists dynClipMeltAmount;"),
        json!(true)
    );
}
