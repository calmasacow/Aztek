//! The Python API 1.0 MThreadAsync: init and release, a task that runs with its completion callback, and the argument
//! checks.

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
fn python_api_mthreadasync() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

a = om.MThreadAsync
print(a.className(), a.init() is None)
seen = []
print(a.createTask(lambda data: seen.append(("task", data)), "job", lambda data: seen.append(("done", data)), None) is None)
print(seen)
print(a.release() is None)
try:
    a.createTask("not callable", 0, None, None)
    print("accepted")
except RuntimeError:
    print("bad task")
try:
    a.createTask(lambda d: None, 0, "not callable", None)
    print("accepted")
except RuntimeError:
    print("bad callback")
try:
    a.createTask(lambda d: None, 0, None, object())
    print("accepted")
except RuntimeError:
    print("bad root")
print("COUNT", len([x for x in dir(a) if not x.startswith("_")]))
"#,
        &[
            "MThreadAsync True",
            "True",
            "[('task', 'job'), ('done', 'job')]",
            "True",
            "bad task",
            "bad callback",
            "bad root",
            "COUNT 4",
        ],
    );
}
