//! The Python API 1.0 string array data: making one, reading and writing elements, and handing the array back.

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
fn python_api_mfnstringarraydata() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnStringArrayData()
obj = fn.create()
print(type(obj).__name__, fn.type() == om.MFn.kStringArrayData, fn.length(), fn.className())
arr = om.MStringArray()
arr.append("alpha")
arr.append("beta")
obj = fn.create(arr)
print(fn.length(), len(fn), list(fn.array()), fn[0], fn[1])
print(fn.set("gamma", 1) is None, fn[0], fn[1])
out = om.MStringArray()
out.append("old")
print(fn.copyTo(out) is None, list(out))
print(fn.set(arr) is None, fn.length(), fn[0], fn[1])
fn[0] = "delta"
print(fn[0])
fn2 = om.MFnStringArrayData(obj)
print(fn2.length(), fn2[1], fn2.object() == obj)
try:
    fn.set("x", 9)
except RuntimeError as e:
    print("index" in str(e).lower())
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); cube = om.MObject(); sel.getDependNode(0, cube)
try:
    om.MFnStringArrayData(cube)
    print("no failure")
except RuntimeError:
    print("not data")
print(om.MFnStringArrayData().create(om.MStringArray()) is not None)
"#,
        &[
            "MObject True 0 MFnStringArrayData",
            "2 2 ['alpha', 'beta'] alpha beta",
            "True alpha gamma",
            "True ['alpha', 'gamma']",
            "True 2 alpha beta",
            "delta",
            "2 beta True",
            "True",
            "not data",
            "True",
        ],
    );
}
