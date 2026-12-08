//! Python 1.0 user event registration, dispatch, and callback lifetime.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn user_event_lifecycle() {
    let script = CString::new(
        r#"
from maya.OpenMaya import MMessage, MUserEventMessage as events

def expect_error(call, *args):
    try:
        call(*args)
    except RuntimeError:
        return
    raise AssertionError("expected RuntimeError")

name = "aztekUserEventTest"
assert events.className() == "MUserEventMessage"
assert not events.isUserEvent(name)
expect_error(events.registerUserEvent, "")
expect_error(events.postUserEvent, name)
expect_error(events.addUserEventCallback, name, print)
assert events.registerUserEvent(name) is None
assert events.isUserEvent(name)
expect_error(events.registerUserEvent, name)
expect_error(events.addUserEventCallback, name, None)

seen = []
default = object()
def receive(data):
    seen.append((MMessage.currentCallbackId(), data))

first = events.addUserEventCallback(name, receive, default)
second = events.addUserEventCallback(name, receive)
assert first != second
assert events.postUserEvent(name) is None
assert seen == [(first, default), (second, None)]
assert MMessage.currentCallbackId() == 0

MMessage.removeCallback(first)
events.postUserEvent(name, False)
assert seen[-1] == (second, False)
assert len(seen) == 3

assert events.deregisterUserEvent(name) is None
assert not events.isUserEvent(name)
expect_error(MMessage.removeCallback, second)
expect_error(events.deregisterUserEvent, name)
events.registerUserEvent(name)
events.postUserEvent(name)
assert len(seen) == 3

def retire(data):
    assert MMessage.currentCallbackId() == retiring
    events.deregisterUserEvent(name)

retiring = events.addUserEventCallback(name, retire)
events.addUserEventCallback(name, receive)
events.postUserEvent(name)
assert not events.isUserEvent(name)
assert MMessage.currentCallbackId() == 0
assert len(seen) == 3
print("user event lifecycle passed")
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
            .any(|entry| entry["text"] == "user event lifecycle passed"),
        "{log}"
    );
}
