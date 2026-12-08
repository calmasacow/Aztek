//! Python 1.0 DG context guard lifetime and nested restoration.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn dg_context_guard() {
    let script = CString::new(
        r#"
from maya.OpenMaya import MDGContext, MDGContextGuard, MTime

normal = MDGContext()
normal.makeCurrent()
assert normal.isCurrent()
try:
    MDGContextGuard(None)
except TypeError:
    pass
else:
    raise AssertionError("invalid context was accepted")
assert normal.isCurrent()

first = MDGContext(MTime(12, MTime.kFilm))
second = MDGContext(MTime(36, MTime.kFilm))
outer = MDGContextGuard(first)
assert first.isCurrent()
assert MDGContext.current().getTime().value == 12
inner = MDGContextGuard(second)
assert second.isCurrent()
assert MDGContext.current().getTime().value == 36
del inner
assert first.isCurrent()

back_to_normal = MDGContextGuard(normal)
assert MDGContext.current().isNormal()
del back_to_normal
assert first.isCurrent()
del outer
assert normal.isCurrent()
print("DG context guard passed")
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
            .any(|entry| entry["text"] == "DG context guard passed"),
        "{log}"
    );
}
