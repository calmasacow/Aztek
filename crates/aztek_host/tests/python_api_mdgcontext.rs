//! The Python API 1.0 DG context: the current context beacons and restores as calls run.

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

fn current_context() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
normal = om.MDGContext()
print(normal.isNormal(), normal.isCurrent(), om.MDGContext.current().isNormal())
later = om.MDGContext(om.MTime(12.0))
before = later.makeCurrent()
print(later.isCurrent(), om.MDGContext.current().getTime().value)
print(before.isCurrent(), before.isNormal())
restore = before.makeCurrent()
print(restore.isCurrent(), om.MDGContext.current().isNormal(), later.isCurrent())
a = om.MDGContext(om.MTime(3.0))
b = om.MDGContext(om.MTime(4.0))
a.makeCurrent()
print(a.isCurrent(), b.isCurrent(), om.MDGContext.current().getTime().value)
om.MDGContext(om.MTime(3.0)).makeCurrent()
print(a.isCurrent(), om.MDGContext.current().getTime().value)
print(om.MDGContext.className())
"#,
        &[
            "True True True",
            "True 12.0",
            "False True",
            "False True False",
            "True False 3.0",
            "True 3.0",
            "MDGContext",
        ],
    );
}

fn run() {
    current_context();
}

#[test]
fn python_api_mdgcontext() {
    run();
}
