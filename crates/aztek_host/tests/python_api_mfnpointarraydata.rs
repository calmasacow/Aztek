//! maya.OpenMaya.MFnPointArrayData: creating a point array, reading and writing elements, replacing the whole array
//! and copying it out.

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
fn python_api_mfnpointarraydata() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
def pts(values):
    a = om.MPointArray()
    for v in values:
        a.append(om.MPoint(v))
    return a
fn = om.MFnPointArrayData()
print(om.MFnPointArrayData.className(), fn.object().isNull())
data = fn.create()
print(data.apiType() == om.MFn.kPointArrayData, fn.type() == om.MFn.kPointArrayData, fn.length())
made = fn.create(pts([(1, 2, 3), (4, 5, 6)]))
print(fn.length(), [tuple(round(x, 3) for x in p) for p in fn.array()])
fn2 = om.MFnPointArrayData(made)
print(fn2.length(), tuple(round(x, 3) for x in fn2[1]), fn2[0] == om.MPoint(1, 2, 3))
print(fn2.set(om.MPoint(7, 8, 9), 0) is None)
print(tuple(round(x, 3) for x in fn2[0]))
fn2[1] = om.MPoint(0, 1, 0)
print(tuple(round(x, 3) for x in fn2[1]))
print(fn2.set(pts([(2, 0, 0), (0, 3, 0), (0, 0, 4)])) is None, fn2.length())
out = om.MPointArray()
print(fn2.copyTo(out) is None, len(out), tuple(round(x, 3) for x in out[2]), out[2] == om.MPoint(0, 0, 4))
print([tuple(round(x, 3) for x in p) for p in fn2.array()])
print(fn.length(), fn.object().apiType() == om.MFn.kPointArrayData)
try:
    fn2.set(om.MPoint(1, 1, 1), 20)
    print("set ok")
except IndexError:
    print("set refused")
try:
    om.MFnPointArrayData(om.MObject())
    print("null accepted")
except RuntimeError:
    print("null refused")
"#,
        &[
            "MFnPointArrayData True",
            "True True 0",
            "2 [(1.0, 2.0, 3.0, 1.0), (4.0, 5.0, 6.0, 1.0)]",
            "2 (4.0, 5.0, 6.0, 1.0) True",
            "True",
            "(7.0, 8.0, 9.0, 1.0)",
            "(0.0, 1.0, 0.0, 1.0)",
            "True 3",
            "True 3 (0.0, 0.0, 4.0, 1.0) True",
            "[(2.0, 0.0, 0.0, 1.0), (0.0, 3.0, 0.0, 1.0), (0.0, 0.0, 4.0, 1.0)]",
            "3 True",
            "set refused",
            "null refused",
        ],
    );
}
