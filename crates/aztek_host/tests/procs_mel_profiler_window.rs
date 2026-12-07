//! The MEL profiler window: starting and stopping sampling, resetting, profiling a procedure and a script, and writing
//! the call graph.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "melProfilerWindow.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source melProfilerWindow;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn sampling_starts_stops_and_resets() {
    let mut c = Core::new();
    ok(&mut c, "source melProfilerWindow;");
    ok(&mut c, "startProfiling(\"procs\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSampling;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSheet;"), json!("procs"));
    ok(&mut c, "stopProfiling(\"procs\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSampling;"), json!(0));
    assert!(ok(&mut c, "optionVar -query melProfilerEventCount;").is_number());
    ok(&mut c, "resetData(\"procs\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerEventCount;"), json!(0));
}

#[test]
fn a_procedure_and_a_script_are_profiled() {
    let mut c = Core::new();
    ok(&mut c, "source melProfilerWindow;");
    ok(&mut c, "profileProc(\"profileScriptFileHelper\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerProc;"), json!("profileScriptFileHelper"));
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSampling;"), json!(1));
    ok(&mut c, "stopProfiling(\"procs\");");
    ok(&mut c, "profileScriptFile(\"\", \"procs\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSampling;"), json!(0));
    ok(&mut c, "profileScriptFileHelper(\"procs\");");
}

#[test]
fn the_call_graph_is_written_and_the_window_opens() {
    let mut c = Core::new();
    ok(&mut c, "source melProfilerWindow;");
    ok(&mut c, "writeCallGraphData(\"/tmp/opencode/mel_profile.txt\", \"procs\");");
    assert_eq!(
        ok(&mut c, "optionVar -query melProfilerOutput;"),
        json!("/tmp/opencode/mel_profile.txt")
    );
    ok(&mut c, "saveCallGraphWindow(\"procs\");");
    assert_eq!(ok(&mut c, "optionVar -query melProfilerSaved;"), json!(1));
    ok(&mut c, "melProfilerWindow();");
    assert_eq!(ok(&mut c, "window -exists melProfilerWindow;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -query melProfilerWindowOpen;"), json!(1));
}
