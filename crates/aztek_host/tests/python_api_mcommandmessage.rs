//! The Python API 1.0 MCommandMessage: the message and procedure types and the four callback registrations.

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
fn python_api_mcommandmessage() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

m = om.MCommandMessage
print(m.className())
print(m.kHistory, m.kDisplay, m.kInfo, m.kWarning, m.kError, m.kResult, m.kStackTrace)
print(m.kMELProc, m.kMELCommand)
ids = [
    m.addCommandCallback(lambda *a: None),
    m.addCommandOutputCallback(lambda *a: None),
    m.addCommandOutputFilterCallback(lambda *a: None),
    m.addProcCallback(lambda *a: None),
]
print(all(isinstance(i, int) and i > 0 for i in ids), len(set(ids)) == 4)
for i in ids:
    m.removeCallback(i)
try:
    m.addCommandCallback(1)
    print("accepted")
except RuntimeError:
    print("bad callback")
try:
    m.addProcCallback(1, None)
    print("accepted")
except RuntimeError:
    print("bad proc callback")
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MCommandMessage",
            "0 1 2 3 4 5 6",
            "0 1",
            "True True",
            "bad callback",
            "bad proc callback",
            "COUNT 24",
        ],
    );
}
