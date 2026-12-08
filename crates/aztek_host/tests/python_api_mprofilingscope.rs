//! Python 1.0 profiling scope lifetime and recorder resets.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn profiling_scope() {
    let script = CString::new(
        r#"
from maya.OpenMaya import MProfiler as profiler, MProfilingScope as Scope

assert Scope.className() == "MProfilingScope"
category = profiler.addCategory("scope test")
color = profiler.kColorB_L2
idle = Scope(category, color, "idle")
assert profiler.getEventCount() == 0
del idle

profiler.setRecordingActive(True)
scope = Scope(category, color, "scoped", "recorded")
assert profiler.getEventCount() == 1
assert profiler.getEventName(0) == "scoped"
assert profiler.getDescription(0) == "recorded"
assert profiler.getColor(0) == color
assert profiler.getEventCategory(0) == category
assert profiler.getEventDuration(0) == 0
del scope
assert profiler.getEventDuration(0) > 0
assert not profiler.isSignalEvent(0)

profiler.resetRecording()
stale = Scope(category, color, "stale")
profiler.resetRecording()
replacement = Scope(category, color, "replacement")
del stale
assert profiler.getEventDuration(0) == 0
del replacement
assert profiler.getEventDuration(0) > 0
profiler.setRecordingActive(False)
profiler.resetRecording()
print("profiling scope passed")
"#,
    )
    .unwrap();
    aztek_python(script.as_ptr());
    let ptr = aztek_take_log();
    let log: Value = serde_json::from_slice(unsafe { CStr::from_ptr(ptr) }.to_bytes()).unwrap();
    aztek_free(ptr);
    let entries = log.as_array().unwrap();
    assert!(entries.iter().all(|entry| entry["kind"] != 2), "{log}");
    assert!(
        entries
            .iter()
            .any(|entry| entry["text"] == "profiling scope passed"),
        "{log}"
    );
}
