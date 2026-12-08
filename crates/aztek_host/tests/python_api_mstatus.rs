//! The Python API 1.0 status: setting a code from a bool and marking success.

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

fn codes() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
s = om.MStatus()
print(s.statusCode(), s.error(), bool(s))
print(s.set(False, om.MStatus.kInvalidParameter, 0), s.statusCode(), s.error(), bool(s))
print(s.errorString())
s.setSuccess()
s.pAPIerror("probe.py", 7)
print(s.statusCode())
print(s.set(True, om.MStatus.kFailure, 0), s.statusCode(), s.error())
s.set(False, om.MStatus.kNotFound, 0)
print(s.statusCode() == om.MStatus.kNotFound, s.errorString() != "")
s.setSuccess()
print(s.statusCode(), s.error(), s.errorString())
t = om.MStatus(om.MStatus.kNotImplemented)
print(t.statusCode(), t == om.MStatus.kNotImplemented, t == s)
t.set(True, om.MStatus.kFailure, 0)
print(t.statusCode(), t.error())
print(om.MStatus.kSuccess, om.MStatus.kFailure, om.MStatus.kNotImplemented, om.MStatus.kEndOfFile)
"#,
        &[
            "0 False True",
            "None 3 True False",
            "(kFailure)",
            "0",
            "None 0 False",
            "True True",
            "0 False ",
            "6 True False",
            "0 False",
            "0 1 6 8",
        ],
    );
}

fn run() {
    codes();
}

#[test]
fn python_api_mstatus() {
    run();
}
