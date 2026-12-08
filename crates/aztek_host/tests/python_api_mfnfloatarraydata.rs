//! The Python API 1.0 float array data: making one, reading and writing elements, and handing the array back.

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
fn python_api_mfnfloatarraydata() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnFloatArrayData()
obj = fn.create()
print(type(obj).__name__, fn.type() == om.MFn.kFloatArrayData, fn.length(), fn.className())
arr = om.MFloatArray()
arr.append(1.0)
arr.append(2.5)
obj = fn.create(arr)
print(fn.length(), len(fn), list(fn.array()), fn[0], fn[1])
print(fn.set(3.25, 0) is None, round(fn[0], 4), round(fn[1], 4))
out = om.MFloatArray()
out.append(9.0)
print(fn.copyTo(out) is None, list(out))
print(fn.set(arr) is None, fn.length(), round(fn[0], 4), round(fn[1], 4))
fn[0] = 7.5
print(round(fn[0], 4))
fn2 = om.MFnFloatArrayData(obj)
print(fn2.length(), round(fn2[1], 4), fn2.object() == obj)
try:
    fn.set(1.0, 9)
except RuntimeError as e:
    print("index" in str(e).lower())
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); cube = om.MObject(); sel.getDependNode(0, cube)
try:
    om.MFnFloatArrayData(cube)
    print("no failure")
except RuntimeError:
    print("not data")
print(om.MFnFloatArrayData().create(om.MFloatArray()) is not None)
"#,
        &[
            "MObject True 0 MFnFloatArrayData",
            "2 2 [1.0, 2.5] 1.0 2.5",
            "True 3.25 2.5",
            "True [3.25, 2.5]",
            "True 2 1.0 2.5",
            "7.5",
            "2 2.5 True",
            "True",
            "not data",
            "True",
        ],
    );
}
