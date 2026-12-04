//! The UV snapshot options: file, size, format and command text.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "performUVSnapshot.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source performUVSnapshot;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_snapshot_options_work() {
    let mut c = Core::new(); ok(&mut c, "source performUVSnapshot;");
    ok(&mut c, "UVSnapshotSetup(\"\", 1);");
    let cmd = ok(&mut c, "performUVSnapshot();");
    assert!(cmd.as_str().unwrap().contains("uvSnapshot"));
    assert!(cmd.as_str().unwrap().contains("512"));
    ok(&mut c, "UVSnapshotBrowseCallBack(\"snapshot.png\", \"png\");");
    assert_eq!(ok(&mut c, "optionVar -query uvSnapshotFile;"), json!("snapshot.png"));
    let cmd2 = ok(&mut c, "performUVSnapshot();");
    assert!(cmd2.as_str().unwrap().contains("snapshot.png"));
    ok(&mut c, "UVSnapshotBrowse(); UVSnapshotCallback(\"\", 1); uvSnapshotCtrlChanged(); UVSnapshotDoDrawUV(); UVSnapshotFileNameUpdate(); UVSnapshotStoreRatio(); UVSnapshotUpdateX(); UVSnapshotUpdateY();");
    assert_eq!(ok(&mut c, "optionVar -query uvSnapshotDrawUV;"), json!(1));
    assert!(ok(&mut c, "optionVar -query uvSnapshotRatio;").as_f64().unwrap() > 0.0);
}
