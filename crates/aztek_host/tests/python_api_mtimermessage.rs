//! The Python API 1.0 MTimerMessage: a timer callback fired at idle, its elapsed times, its removal and the sleep hook.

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
fn python_api_mtimermessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MTimerMessage
print(m.className())
slept = []
print(m.setSleepCallback(lambda: slept.append(1)) is None)
print(callable(m.sleepCallback()), m.setSleepCallback(None) is None, m.sleepCallback() is None)
cmds.newScene()
seen = []
one = m.addTimerCallback(0.0, lambda elapsed, last, cd: seen.append((elapsed >= 0.0, last >= 0.0, cd)), "client")
print(isinstance(one, int) and one > 0)
cmds.flushIdleQueue()
print(len(seen) >= 1, seen[0][2] if seen else None, all(a and b for a, b, _ in seen))
m.removeCallback(one)
before = len(seen)
cmds.flushIdleQueue()
print(len(seen) == before)
try:
    m.addTimerCallback(-1.0, lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad period")
try:
    m.addTimerCallback(1.0, "not callable")
except RuntimeError:
    print("bad callback")
names = ["addTimerCallback", "setSleepCallback", "sleepCallback", "className", "removeCallback"]
print(all(callable(getattr(m, n)) for n in names))
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MTimerMessage",
            "True",
            "True True True",
            "True",
            "True client True",
            "True",
            "bad period",
            "bad callback",
            "True",
            "COUNT 14",
        ],
    );
}
