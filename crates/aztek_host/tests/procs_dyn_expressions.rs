//! The particle expression helpers: apply, display, create, query and state.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "dynExpressions.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source dynExpressions;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_expression_helpers_work() {
    let mut c = Core::new(); ok(&mut c, "source dynExpressions;");
    ok(&mut c, "particle -n dynP;");
    assert_eq!(ok(&mut c, "EEisParticle(\"dynP\");"), json!(1));
    assert_eq!(ok(&mut c, "EEisValidDynAttr(\"opacityPP\");"), json!(1));
    assert_eq!(ok(&mut c, "EEisDynExpression(\"dynP.opacityPP\");"), json!(1));
    ok(&mut c, "EEdynExpressionCmd(0, \"dynP.opacityPP = 1;\", \"dynP\");");
    assert_eq!(ok(&mut c, "optionVar -query eeParticleExpression;"), json!("dynP.opacityPP = 1;"));
    ok(&mut c, "EEapplyParticleExpression(\"dynP.opacityPP = 0.5;\"); EEdisplayParticleExpression(\"dynP.opacityPP\", \"dynP.opacityPP = 0.5;\");");
    assert_eq!(ok(&mut c, "optionVar -query eeParticleDisplayAttr;"), json!("dynP.opacityPP"));
    ok(&mut c, "EEonlyLaunchParticleEditor(\"dynP\", \"opacityPP\"); EEparticleListChanged(\"dynP\"); EErestoreParticleExpression();");
    assert_eq!(ok(&mut c, "optionVar -query eeParticleListNode;"), json!("dynP"));
}
