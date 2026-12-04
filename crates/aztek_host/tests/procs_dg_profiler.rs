//! The DG profiler: window, filters, highlights and profile output state.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "dgProfiler.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source dgProfiler;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_profiler_state_works() {
    let mut c = Core::new(); ok(&mut c, "source dgProfiler;");
    ok(&mut c, "dgProfiler();");
    assert_eq!(ok(&mut c, "window -exists dgProfilerWindow;"), json!(true));
    ok(&mut c, "filterGraphTable(1, \"sheet1\"); highlightGraphTable(1, \"sheet1\"); profile(\"sheet1\");");
    assert_eq!(ok(&mut c, "optionVar -query dgProfileFilter;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query dgProfileRuns;"), json!(1));
    ok(&mut c, "optionVar -stringValue dgProfileSelectedNode \"node1\";");
    assert_eq!(ok(&mut c, "graphSelectedNode(\"sheet1\");"), json!("node1"));
    ok(&mut c, "window dgWin; columnLayout dgLayout; floatField dgProfileHighlightField; textField dgProfileFilterField;");
    ok(&mut c, "setHighlightPercentage(\"sheet1\"); setNodeTypeFilter(\"sheet1\");");
    assert_eq!(ok(&mut c, "optionVar -query dgProfileSheet;"), json!("sheet1"));
    ok(&mut c, "saveSpreadsheetDataWindow(\"sheet2\"); writeProfileData(\"profile.txt\", \"sheet2\"); resetDGTable(\"sheet1\");");
    assert_eq!(ok(&mut c, "optionVar -query dgProfileOutputFile;"), json!("profile.txt"));
    assert_eq!(ok(&mut c, "optionVar -query dgProfileReset;"), json!(1));
}
