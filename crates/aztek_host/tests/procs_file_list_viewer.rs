//! The obsolete file list viewer: its entry points remain and the export helper keeps its result.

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
            (f.len() >= 4 && f[3] == "fileListViewer.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source fileListViewer;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_obsolete_callbacks_and_export_work() {
    let mut c = Core::new();
    ok(&mut c, "source fileListViewer;");
    for call in [
        "refreshViewCallback();", "fileSelected();", "activateCallback();", "deactivateCallback();",
        "selectCallback();", "moveToCallback();", "removeCallback();", "createReference();",
        "importReference();", "exportAsReference();",
    ] {
        ok(&mut c, call);
    }
    assert_eq!(ok(&mut c, "doExportAsReference(\"scene.ma\", \"mayaAscii\");"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query fileListViewerExportFile;"), json!("scene.ma"));
    assert_eq!(ok(&mut c, "optionVar -query fileListViewerExportType;"), json!("mayaAscii"));
    assert!(ok(&mut c, "optionVar -query fileListViewerObsoleteCalls;").as_i64().unwrap() >= 10);
}
