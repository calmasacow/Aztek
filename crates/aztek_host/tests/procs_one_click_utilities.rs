//! The one-click utilities: scene lists, selection helpers, send/receive state and filenames.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "oneClickUtilities.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source oneClickUtilities;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_selection_and_send_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source oneClickUtilities;");
    ok(&mut c, "polyCube -n ocRoot; group -n ocGroup; parent ocRoot ocGroup;");
    let scene = ok(&mut c, "getEntireSceneNoCameras();");
    assert!(scene.as_array().unwrap().len() >= 2);
    let kept = ok(&mut c, "validatePreviousSendList({\"ocRoot\", \"missingNode\"});");
    assert_eq!(kept, json!(["ocRoot"]));
    ok(&mut c, "select -clear; oneClickSelectRoot(\"ocRoot\");");
    assert!(!ok(&mut c, "ls -selection;").as_array().unwrap().is_empty());
    let file = ok(&mut c, "getOneClickSendFilename(\"oneClickTest\");");
    assert!(file.as_str().unwrap().contains("oneClickTest"));
    let sent = ok(&mut c, "doOneClickSendOperation(\"preset\", \"file.fbx\", 1, \"persp\", \"true\", 1, 1);");
    assert!(sent.as_str().unwrap().contains("file.fbx"));
    assert_eq!(ok(&mut c, "optionVar -query oneClickLastSendPreset;"), json!("preset"));
    let received = ok(&mut c, "doOneClickReceiveOperation(\"preset\", \"file.fbx\", 1, 0, 1);");
    assert!(received.as_str().unwrap().contains("file.fbx"));
    assert_eq!(ok(&mut c, "optionVar -query oneClickLastReceiveFile;"), json!("file.fbx"));
    ok(&mut c, "oneClickConstraintTargetValidation({}); addBlendShapeTargetsForSelection(); addSkinRelatedToSelection(); doOneClickSelectHikSkeleton(\"ocRoot\");");
    assert_eq!(ok(&mut c, "getOneClickRestrictedUpdateVal();"), json!(1));
}
