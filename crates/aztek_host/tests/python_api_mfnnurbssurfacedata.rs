//! The Python API 1.0 MFnNurbsSurfaceData: NURBS-surface geometry as a value.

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
fn python_api_mfnnurbssurfacedata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

fn = om.MFnNurbsSurfaceData()
o = fn.create()
print(o.isNull(), fn.type() == om.MFn.kNurbsSurfaceData)
fn.setObject(o)
print(fn.object().isNull(), fn.matrixIsIdentity(), fn.hasObjectGroup(2))
print(fn.addObjectGroup(2) is fn, fn.hasObjectGroup(2))
try:
    fn.setObject(om.MObject())
    print("no raise")
except RuntimeError:
    print("raised")
print(om.MFnNurbsSurfaceData.className())
"#,
        &[
            "False True",
            "False True False",
            "True True",
            "raised",
            "MFnNurbsSurfaceData",
        ],
    );
}
