//! The Python API 1.0 MProfilingScope: a profiled block opens an event and deleting the scope closes it.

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
fn python_api_mprofilingscope() {
    aztek_init();
    expect(
        r#"
import gc
import maya.OpenMaya as om

print(om.MProfilingScope.className())
om.MProfiler.resetRecording()
om.MProfiler.setRecordingActive(True)
cat = om.MProfiler.addCategory("scope")
print(cat >= 0)
scope = om.MProfilingScope(cat, om.MProfiler.kColorA_L1, "work", "described")
print(om.MProfiler.getEventCount(), om.MProfiler.getEventName(0), om.MProfiler.getDescription(0))
print(om.MProfiler.getEventCategory(0) == cat, om.MProfiler.getEventDuration(0))
total = 0
for i in range(20000):
    total += i
del scope
gc.collect()
print(om.MProfiler.getEventCount(), om.MProfiler.getEventDuration(0) > 0, om.MProfiler.getEventTime(0) >= 0)
om.MProfiler.setRecordingActive(False)
off = om.MProfilingScope(cat, om.MProfiler.kColorA_L1, "off")
del off
gc.collect()
print(om.MProfiler.getEventCount())
print("COUNT", len([n for n in dir(om.MProfilingScope) if not n.startswith("_")]))
"#,
        &[
            "MProfilingScope",
            "True",
            "1 work described",
            "True 0",
            "1 True True",
            "1",
            "COUNT 1",
        ],
    );
}
