//! The per-particle rows: the connection text, break, ramp and delete steps and the page.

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
            (f.len() >= 4 && f[3] == "AEgenericPerParticle.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn particle_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n gpp1; addAttr -ln particleSize -at double gpp1; addAttr -ln particleColor -at double3 gpp1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEgenericPerParticle;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_attribute_test_and_connection_text_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEgenericPerParticle;");
    particle_node(&mut c);
    assert_eq!(
        ok(&mut c, "AEattrDblExists(\"gpp1\", \"particleSize\");"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "AEattrDblExists(\"gpp1\", \"nope\");"), json!(0));
    assert_eq!(
        ok(&mut c, "AEgenericConnectText(\"gpp1\", \"particleSize\");"),
        json!("")
    );
    ok(&mut c, "createNode ramp -n ramp1;");
    ok(
        &mut c,
        "AEconnectAttrDoIt(\"ramp1\", \"outAlpha\", \"gpp1.particleSize\");",
    );
    assert_eq!(
        ok(&mut c, "AEgenericConnectText(\"gpp1\", \"particleSize\");"),
        json!("ramp1.outAlpha")
    );
    ok(
        &mut c,
        "AEgenericBreakConnection(\"\", \"ramp1.outAlpha\", \"gpp1.particleSize\");",
    );
    assert_eq!(
        ok(&mut c, "AEgenericConnectText(\"gpp1\", \"particleSize\");"),
        json!("")
    );
}

#[test]
fn the_row_actions_create_a_ramp_and_delete_the_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source AEgenericPerParticle;");
    particle_node(&mut c);
    ok(
        &mut c,
        "window gppWin; columnLayout gppLayout; textField AEgppText_particleSize;",
    );
    ok(
        &mut c,
        "AEgenericCreateRamp(\"gpp1\", \"particleSize\", \"\");",
    );
    assert_eq!(
        ok(&mut c, "AEgenericConnectText(\"gpp1\", \"particleSize\");")
            .as_str()
            .map(|s| s.contains("ramp")),
        Some(true)
    );
    ok(&mut c, "AEgenericUpdateOneTextfield(\"gpp1\", \"particleSize\", \"\"); AEgenericUpdateAllTextfields(\"gpp1\");");
    ok(
        &mut c,
        "AEgenericAttrPopupMenu(\"gppLayout\", \"gpp1\", \"particleSize\", \"double\", \"\");",
    );
    ok(
        &mut c,
        "AEgenericPopupBuild(\"gpp1\", \"particleSize\", \"\");",
    );
    ok(&mut c, "deleteUI -window gppWin;");
    ok(&mut c, "AEgenericDeleteAttr(\"gpp1\", \"particleSize\");");
    assert_eq!(
        ok(&mut c, "AEattrDblExists(\"gpp1\", \"particleSize\");"),
        json!(0)
    );
}

#[test]
fn breaking_every_connection_deletes_the_mapper() {
    let mut c = Core::new();
    ok(&mut c, "source AEgenericPerParticle;");
    particle_node(&mut c);
    ok(
        &mut c,
        "createNode ramp -n mapper1; connectAttr mapper1.outAlpha gpp1.particleSize;",
    );
    ok(
        &mut c,
        "AEgenericDeleteMapper(\"gpp1\", \"mapper1\", \"\");",
    );
    assert_eq!(ok(&mut c, "objExists mapper1;"), json!(false));
}

#[test]
fn the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEgenericPerParticle;");
    particle_node(&mut c);
    ok(
        &mut c,
        "window gppWin; columnLayout gppLayout; AEgenericPerParticle(\"\", \"gpp1\");",
    );
    ok(&mut c, "deleteUI -window gppWin;");
}
