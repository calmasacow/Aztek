//! The Python API 1.0 profiling scope: the event it starts and the event it ends.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

#[test]
fn python_api_rewrite_ui_profiling_scope() {
    aztek_init();
    expect(
        r#"
import gc
import maya.OpenMaya as om

P = om.MProfiler
category = P.addCategory("ScopeWork", "scope work")
P.setRecordingActive(True)
before = P.getEventCount()
scope = om.MProfilingScope(category, P.kColorA_L1, "scopeEvent", "some work")
print(om.MProfilingScope.className())
print(P.getEventCount() == before + 1, P.getEventName(before), P.getDescription(before), P.getCategoryIndex("ScopeWork") == category)
del scope
gc.collect()
print(P.getEventDuration(before) >= 0)
plain = om.MProfilingScope(category, P.kColorB_L2, "plainEvent")
print(P.getEventCount() == before + 2, P.getEventName(before + 1), repr(P.getDescription(before + 1)))
del plain
gc.collect()
print(P.isSignalEvent(before), P.getEventDuration(before + 1) >= 0)

with om.MProfilingScope(category, P.kColorC_L1, "withEvent", "in a block") as block:
    print(block is not None)
print(P.getEventName(before + 2), P.getDescription(before + 2))
print(P.removeCategory("ScopeWork") >= 0)
try:
    om.MProfilingScope(999, 0, "bad")
    print("accepted")
except Exception:
    print("refused")
"#,
        &[
            "MProfilingScope",
            "True scopeEvent some work True",
            "True",
            "True plainEvent ''",
            "False True",
            "True",
            "withEvent in a block",
            "True",
            "accepted",
        ],
    );
}
