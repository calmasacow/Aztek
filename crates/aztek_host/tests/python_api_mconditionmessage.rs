//! Python 1.0 condition messages and host callback delivery.

use std::ffi::{CStr, CString};

use aztek_host::{aztek_free, aztek_python, aztek_take_log};
use serde_json::Value;

#[test]
fn condition_message() {
    let script = CString::new(
        r#"
from maya import cmds, utils
from maya.OpenMaya import MConditionMessage as Condition, MMessage, MStringArray

assert Condition.className() == "MConditionMessage"
assert issubclass(Condition, MMessage)
assert Condition.kDefaultAction == 0
assert Condition.kDoNotDoAction == 1
assert Condition.kDoAction == 2
condition = "SomethingSelected"
names = MStringArray()
assert Condition.getConditionNames(names) is None
assert condition in names
assert condition in Condition.getConditionNames()

cube = cmds.polyCube()[0]
cmds.select(clear=True)
utils.processIdleEvents()
assert Condition.getConditionState(condition) is False
seen = []
payload = object()

def receive(state, client):
    seen.append((state, client, MMessage.currentCallbackId()))

callback = Condition.addConditionCallback(condition, receive, payload)
cmds.select(cube)
utils.processIdleEvents()
assert Condition.getConditionState(condition) is True
assert seen == [(True, payload, callback)]
cmds.select(clear=True)
utils.processIdleEvents()
assert seen == [(True, payload, callback), (False, payload, callback)]
MMessage.removeCallback(callback)
cmds.select(cube)
utils.processIdleEvents()
assert len(seen) == 2
print("condition message passed")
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
            .any(|entry| entry["text"] == "condition message passed"),
        "{log}"
    );
}
