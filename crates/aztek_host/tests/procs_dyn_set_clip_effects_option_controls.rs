//! The option controls of the dynamics clip effects: each effect's rows and the factory flag.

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
            (f.len() >= 4 && f[3] == "dynSetClipEffectsOptionControls.mel")
                .then(|| f[0].to_string())
        })
        .collect()
}

fn source_all(c: &mut Core) {
    ok(
        c,
        "source dynSetClipEffectsOptionVars; source dynSetClipEffectsOptionControls;",
    );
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
fn the_shatter_and_crack_rows_are_built() {
    let mut c = Core::new();
    source_all(&mut c);
    ok(&mut c, "window dctrlWin; columnLayout dctrlLayout; setShatterControls(\"dctrlLayout\", 1); setCrackShatterControls(\"dctrlLayout\");");
    assert_eq!(
        ok(&mut c, "intSliderGrp -query -value clipShatterShards;"),
        json!(10)
    );
    assert_eq!(
        ok(&mut c, "intSliderGrp -query -value clipCrackCount;"),
        json!(5)
    );
    ok(&mut c, "intSliderGrp -edit -value 24 clipShatterShards; optionVar -intValue dynClipShatterShards `intSliderGrp -query -value clipShatterShards`;");
    assert_eq!(
        ok(&mut c, "optionVar -query dynClipShatterShards;"),
        json!(24)
    );
    ok(&mut c, "deleteUI -window dctrlWin;");
}

#[test]
fn every_effect_control_row_is_reachable() {
    let mut c = Core::new();
    source_all(&mut c);
    ok(&mut c, "window dctrlWin; columnLayout dctrlLayout;");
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
            &format!("dynSetClipEffectsOptionControls(\"{effect}\", \"dctrlLayout\", 1);"),
        );
    }
    assert_eq!(
        ok(&mut c, "optionMenuGrp -query -value clipFireEmitter;"),
        json!("omni")
    );
    assert_eq!(
        ok(&mut c, "intSliderGrp -query -value clipSurfaceFlowControl;"),
        json!(20)
    );
    ok(&mut c, "deleteUI -window dctrlWin;");
}

#[test]
fn the_callback_rows_keep_the_values() {
    let mut c = Core::new();
    source_all(&mut c);
    ok(&mut c, "window dctrlWin; columnLayout dctrlLayout;");
    ok(&mut c, "setFireControls(\"dctrlLayout\", 0); setFireworksControls(\"dctrlLayout\", 0); setSmokeControls(\"dctrlLayout\", 0); setLightningControls(\"dctrlLayout\", 0); setMeltControls(\"dctrlLayout\", 0); setFlowControls(\"dctrlLayout\", 0); setSurfaceFlowControls(\"dctrlLayout\", 0); setDeleteSurfaceFlowControls(\"dctrlLayout\", 0);");
    assert_eq!(
        ok(&mut c, "floatSliderGrp -query -value clipSmokeRate;"),
        json!(30.0)
    );
    assert_eq!(
        ok(&mut c, "checkBoxGrp -query -value1 clipDeleteFlow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window dctrlWin;");
}
