//! The spot light effects page: colour region, decay region, intensity curve and glow.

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
            (f.len() >= 4 && f[3] == "AEspotLightEffects.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn spot_node(c: &mut Core) {
    ok(
        c,
        "spotLight -n sl1; addAttr -ln colorR -at float sl1; addAttr -ln colorG -at float sl1; addAttr -ln colorB -at float sl1; addAttr -ln decayRate -at float sl1; addAttr -ln lightGlow -at string sl1; setAttr sl1.colorR 0.5; setAttr sl1.colorG 0.6; setAttr sl1.colorB 0.7; setAttr sl1.decayRate 2; setAttr -type \"string\" sl1.lightGlow \"glow1\"; select -r sl1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEspotLightEffects;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_colour_and_decay_regions_follow_the_light() {
    let mut c = Core::new();
    ok(&mut c, "source AEspotLightEffects;");
    spot_node(&mut c);
    ok(&mut c, "window spotWin; columnLayout spotLayout; AEcolorRegionNew(\"colorR\", \"colorG\", \"colorB\"); AEdecayRegionNew(\"decayRate\");");
    assert_eq!(
        ok(&mut c, "floatField -query -value AEColorRegionR;"),
        json!(0.5)
    );
    assert_eq!(
        ok(&mut c, "floatField -query -value AEDecayRegionField;"),
        json!(2.0)
    );
    ok(&mut c, "AEcolorRegionReplace(\"colorR\", \"colorG\", \"colorB\"); AEdecayRegionReplace(\"decayRate\");");
    ok(&mut c, "AEmakeColorRegion(\"0.1\", \"0.2\", \"0.3\");");
    assert_eq!(ok(&mut c, "getAttr sl1.colorR;"), json!(0.1));
    ok(&mut c, "AEmakeDecayRegion(\"3\");");
    assert_eq!(ok(&mut c, "getAttr sl1.decayRate;"), json!(3.0));
    ok(&mut c, "deleteUI -window spotWin;");
}

#[test]
fn the_curve_and_glow_work_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEspotLightEffects;");
    spot_node(&mut c);
    ok(&mut c, "AEmakeCurve(\"spotCurve1\"); select -r sl1;");
    assert_eq!(ok(&mut c, "objExists spotCurve1;"), json!(true));
    ok(
        &mut c,
        "window spotWin; columnLayout spotLayout; AEspotLightGlowNew(\"lightGlow\");",
    );
    assert_eq!(
        ok(&mut c, "textField -query -text AESpotGlowField;"),
        json!("glow1")
    );
    ok(&mut c, "AEintensityCurvePointer(\"spotCurve1\");");
    ok(
        &mut c,
        "AEspotLightGlowReplace(\"lightGlow\"); AEspotLightEffects(\"sl1\");",
    );
    ok(&mut c, "deleteUI -window spotWin;");
}
