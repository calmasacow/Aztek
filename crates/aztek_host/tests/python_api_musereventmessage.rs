//! The Python API 1.0 MUserEventMessage: registering a user event, the callbacks it posts to, removing a callback and
//! deregistering the event.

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
fn python_api_musereventmessage() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

m = om.MUserEventMessage
print(m.className())
print(m.isUserEvent("aztekTest"))
print(m.registerUserEvent("aztekTest") is None, m.isUserEvent("aztekTest"))
seen = []
one = m.addUserEventCallback("aztekTest", lambda data: seen.append(data), "registered")
print(m.postUserEvent("aztekTest") is None, seen)
print(m.postUserEvent("aztekTest", "posted") is None, seen)
m.removeCallback(one)
m.postUserEvent("aztekTest", "after")
print(seen)
two = m.addUserEventCallback("aztekTest", lambda data: seen.append("two:" + str(data)))
m.removeCallbacks(om.MCallbackIdArray([two]))
m.postUserEvent("aztekTest", "gone")
print(seen)
print(m.deregisterUserEvent("aztekTest") is None, m.isUserEvent("aztekTest"))
for call in (lambda: m.addUserEventCallback("aztekTest", lambda d: None), lambda: m.postUserEvent("aztekTest"), lambda: m.deregisterUserEvent("aztekTest")):
    try:
        call()
        print("accepted")
    except RuntimeError:
        print("unknown event")
try:
    m.registerUserEvent("aztekTest")
    m.registerUserEvent("aztekTest")
    print("accepted")
except RuntimeError:
    print("duplicate")
m.deregisterUserEvent("aztekTest")
names = ["registerUserEvent", "isUserEvent", "deregisterUserEvent", "addUserEventCallback", "postUserEvent", "className"]
print(all(callable(getattr(m, n)) for n in names))
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MUserEventMessage",
            "False",
            "True True",
            "True ['registered']",
            "True ['registered', 'posted']",
            "['registered', 'posted']",
            "['registered', 'posted']",
            "True False",
            "unknown event",
            "unknown event",
            "unknown event",
            "duplicate",
            "True",
            "COUNT 16",
        ],
    );
}
