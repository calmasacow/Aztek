//! Python 1.0 string resource identifier construction and value semantics.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn string_resource_id() {
    let script = CString::new(
        r#"
from maya.OpenMaya import MString, MStringResourceId as ResourceId

empty = ResourceId()
assert empty == ResourceId()
assert empty != object()
text = MString("Hello")
original = ResourceId("plugin", "greeting", text)
assert original != empty
assert original == ResourceId("plugin", "greeting", "Hello")
assert original != ResourceId("other", "greeting", "Hello")
assert original != ResourceId("plugin", "other", "Hello")
assert original != ResourceId("plugin", "greeting", "Goodbye")
copy = ResourceId(original)
assert copy == original
original.assign(empty)
assert original == empty
assert copy != original
assert copy.assign(copy) is copy
assert original.assign(copy) is original and original == copy

text.set("Changed")
assert original == ResourceId("plugin", "greeting", "Hello")
try:
    ResourceId("plugin", "greeting")
except TypeError:
    pass
else:
    raise AssertionError("partial resource ID was accepted")
print("string resource ID passed")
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
            .any(|entry| entry["text"] == "string resource ID passed"),
        "{log}"
    );
}
