//! Python 2.0 MUserEventMessage: named user events, callbacks and callback lifetime.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn user_event_lifecycle() {
    let script = CString::new(
        r#"
import maya.api.OpenMaya as om

def expect_error(call, *args):
    try:
        call(*args)
    except RuntimeError:
        return
    raise AssertionError("expected RuntimeError")

name = "aztekUserEventTest2"
assert om.MUserEventMessage.className() == "MUserEventMessage"
assert not om.MUserEventMessage.isUserEvent(name)
expect_error(om.MUserEventMessage.registerUserEvent, "")
expect_error(om.MUserEventMessage.postUserEvent, name)
expect_error(om.MUserEventMessage.addUserEventCallback, name, print)
assert om.MUserEventMessage.registerUserEvent(name) is None
assert om.MUserEventMessage.isUserEvent(name)
expect_error(om.MUserEventMessage.registerUserEvent, name)
expect_error(om.MUserEventMessage.addUserEventCallback, name, None)

seen = []
default = object()
def receive(data):
    seen.append((om.MMessage.currentCallbackId(), data))

first = om.MUserEventMessage.addUserEventCallback(name, receive, default)
second = om.MUserEventMessage.addUserEventCallback(name, receive)
assert first != second
assert om.MUserEventMessage.postUserEvent(name) is None
assert seen == [(first, default), (second, None)]
assert om.MMessage.currentCallbackId() == 0

om.MMessage.removeCallback(first)
om.MUserEventMessage.postUserEvent(name, False)
assert seen[-1] == (second, False)
assert len(seen) == 3

assert om.MUserEventMessage.deregisterUserEvent(name) is None
assert not om.MUserEventMessage.isUserEvent(name)
expect_error(om.MMessage.removeCallback, second)
expect_error(om.MUserEventMessage.deregisterUserEvent, name)
om.MUserEventMessage.registerUserEvent(name)
om.MUserEventMessage.postUserEvent(name)
assert len(seen) == 3

def retire(data):
    assert om.MMessage.currentCallbackId() == retiring
    om.MUserEventMessage.deregisterUserEvent(name)

retiring = om.MUserEventMessage.addUserEventCallback(name, retire)
om.MUserEventMessage.addUserEventCallback(name, receive)
om.MUserEventMessage.postUserEvent(name)
assert not om.MUserEventMessage.isUserEvent(name)
assert om.MMessage.currentCallbackId() == 0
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
        entries.iter().any(|entry| entry["text"] == "user event lifecycle passed"),
        "{log}"
    );
}
