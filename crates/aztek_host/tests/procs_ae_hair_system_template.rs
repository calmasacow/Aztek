//! The hair system page: the collision, noise, nucleus and attract switches and the baldness map.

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
            (f.len() >= 4 && f[3] == "AEhairSystemTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn hair_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n hair1; addAttr -ln bendAnisotropy -at bool hair1; addAttr -ln bendAnisotropyV -at float hair1; addAttr -ln collide -at bool hair1; addAttr -ln collideGround -at bool hair1; addAttr -ln drawCollide -at bool hair1; addAttr -ln noiseMethod -at string hair1; addAttr -ln useNucleus -at bool hair1; addAttr -ln selfCollide -at bool hair1; addAttr -ln startCurveAttract -at float hair1; addAttr -ln baldnessMap -at string hair1; addAttr -ln hairLength -at float hair1; addAttr -ln hairWidth -at float hair1; setAttr hair1.collide 1; setAttr hair1.collideGround 1; setAttr hair1.useNucleus 1; setAttr hair1.selfCollide 1; setAttr hair1.startCurveAttract 0.5; setAttr -type \"string\" hair1.noiseMethod \"perlin\"; select -r hair1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEhairSystemTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_switches_update_the_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEhairSystemTemplate;");
    hair_node(&mut c);
    ok(&mut c, "AEhairSystemUpdateBendAnisotropy(\"hair1\"); AEhairSystemUpdateCollide(\"hair1\"); AEhairSystemUpdateCollideGround(\"hair1\"); AEhairSystemUpdateDrawCollide(\"hair1\"); AEhairSystemUpdateNoiseMethod(\"hair1\"); AEhairSystemUpdateNucleus(\"hair1\"); AEhairSystemUpdateSelfCollide(\"hair1\"); AEhairSystemUpdateStartAttract(\"hair1\");");
    ok(&mut c, "window hairWin; columnLayout hairLayout; textField hairField; _setVis(\"hair1\", \"hairField\", 0); _setVis(\"hair1\", \"hairField\", 1);");
    ok(&mut c, "deleteUI -window hairWin;");
}

#[test]
fn the_baldness_map_rows_and_the_page_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEhairSystemTemplate;");
    hair_node(&mut c);
    ok(
        &mut c,
        "window hairWin; columnLayout hairLayout; AEhsysBaldnessMapNew(\"hair1.baldnessMap\");",
    );
    ok(&mut c, "AEhsysBaldnessMapReplace(\"hair1.baldnessMap\");");
    ok(&mut c, "textField -edit -text \"bald.png\" AEhsysBaldnessField; AEhsysBaldnessMapCB(\"hair1.baldnessMap\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AEhsys_hair1_baldnessMap;"),
        json!("bald.png")
    );
    ok(&mut c, "AEhairSystemTemplate(\"hair1\");");
    ok(&mut c, "deleteUI -window hairWin;");
}

#[test]
fn a_bare_node_still_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEhairSystemTemplate; createNode transform -n bareHair;",
    );
    ok(
        &mut c,
        "window hairWin; columnLayout hairLayout; AEhairSystemTemplate(\"bareHair\");",
    );
    ok(&mut c, "deleteUI -window hairWin;");
}
