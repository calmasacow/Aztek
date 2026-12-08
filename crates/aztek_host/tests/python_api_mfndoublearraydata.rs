//! maya.OpenMaya.MFnDoubleArrayData: creating a double array, reading and writing elements, replacing the whole
//! array, copying it out and using it on a doubleArray plug.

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
fn python_api_mfndoublearraydata() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
fn = om.MFnDoubleArrayData()
print(om.MFnDoubleArrayData.className(), fn.object().isNull())
data = fn.create()
print(data.apiType() == om.MFn.kDoubleArrayData, fn.type() == om.MFn.kDoubleArrayData, fn.length())
made = fn.create([1.5, 2.5, 3.5])
print(fn.length(), list(fn.array()))
fn2 = om.MFnDoubleArrayData(made)
print(fn2.length(), fn2[1], fn2[0] == 1.5)
print(fn2.set(9.25, 0) is None, fn2[0])
fn2[2] = 7
print(fn2[2], type(fn2[2]).__name__)
print(fn2.set([2, 4, 6, 8]) is None, fn2.length(), list(fn2.array()))
out = om.MDoubleArray()
print(fn2.copyTo(out) is None, len(out), list(out))
print(fn.length(), fn.hasObj(made))
cmds.polyCube(n="box")
cmds.addAttr("box", longName="w", dataType="doubleArray")
sel = om.MSelectionList(); sel.add("box")
node = om.MObject(); sel.getDependNode(0, node)
fnd = om.MFnDependencyNode(node)
plug = fnd.findPlug("w", False)
value = om.MFnDoubleArrayData()
value.create([0.5, 1.5])
plug.setMObject(value.object())
print(cmds.getAttr("box.w"))
print(value.set(4.5, 1) is None, cmds.getAttr("box.w"))
try:
    fn2.set(1.0, 30)
    print("set ok")
except IndexError:
    print("set refused")
try:
    om.MFnDoubleArrayData(om.MObject())
    print("null accepted")
except RuntimeError:
    print("null refused")
"#,
        &[
            "MFnDoubleArrayData True",
            "True True 0",
            "3 [1.5, 2.5, 3.5]",
            "3 2.5 True",
            "True 9.25",
            "7.0 float",
            "True 4 [2.0, 4.0, 6.0, 8.0]",
            "True 4 [2.0, 4.0, 6.0, 8.0]",
            "4 True",
            "[0.5, 1.5]",
            "True [0.5, 1.5]",
            "set refused",
            "null refused",
        ],
    );
}
