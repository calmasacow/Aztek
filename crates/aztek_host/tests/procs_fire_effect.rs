//! The legacy fire effect: the particle and its attributes, emitter, fields, shader and ramps.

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
            (f.len() >= 4 && f[3] == "fireEffect.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source fireEffect;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_fire_effect_is_made_and_set() {
    let mut c = Core::new();
    ok(&mut c, "source fireEffect;");
    let name = ok(&mut c, "fireEffect(\"fireTest\", \"\", \"point\");");
    let name = name.as_str().unwrap().to_string();
    assert!(!name.is_empty());
    assert_eq!(ok(&mut c, &format!("objExists {name};")), json!(true));
    assert_eq!(ok(&mut c, "optionVar -query fireEffectParticle;"), json!(name));
    ok(&mut c, "fireEffectSetFireAttributes(\"fireTest\", 2.0, 30.0, 1.5, 0.5, 0.7, 80.0, 0.0, 1.0, 0.0, 0.2, 200.0);");
    assert_eq!(ok(&mut c, "optionVar -query fireEffectEmitter;").as_str().unwrap().is_empty(), false);
    ok(&mut c, "reSelectOriginalList({\"fireTest\"});");
    let shader = ok(&mut c, "createFireParticleCloudShader(\"fireTestShape\");");
    assert!(!shader.as_str().unwrap().is_empty());
    let ramps = ok(&mut c, &format!("createFireShaderRamps(\"{}\");", shader.as_str().unwrap()));
    assert!(ramps.as_array().is_some());
    ok(&mut c, &format!("createFireCraterBlobMap(\"{}\", \"fireTestShape\");", shader.as_str().unwrap()));
    ok(&mut c, "createFireRadiusRamp(\"fireTestShape\"); createGravityField(\"fireTestShape\"); createTurbulenceField(\"fireTestShape\");");
}
