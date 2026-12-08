//! maya.OpenMaya.MObjectHandle: the object reference and the stable hash code.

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

fn handles() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="cube")
cmds.polySphere(n="ball")
sel = om.MSelectionList(); sel.add("cube"); sel.add("ball")
cube = om.MObject(); sel.getDependNode(0, cube)
ball = om.MObject(); sel.getDependNode(1, ball)
h = om.MObjectHandle(cube)
print(h.isValid(), h.objectHashCode(cube) == h.hashCode(), h.hashCode() > 0)
print(h.objectRef() == cube, h.object() == h.objectRef(), h.objectRef().apiType() == om.MFn.kTransform)
other = om.MObjectHandle(cube)
print(other.hashCode() == h.hashCode())
b = om.MObjectHandle(ball)
print(b.hashCode() != h.hashCode(), om.MObjectHandle.objectHashCode(ball) != om.MObjectHandle.objectHashCode(cube))
empty = om.MObjectHandle()
print(empty.isValid(), empty.hashCode(), empty.objectRef().isNull(), om.MObjectHandle.objectHashCode(om.MObject()))
print(h.objectRef() == other.objectRef())
"#,
        &[
            "True True True",
            "True True True",
            "True",
            "True True",
            "False 0 True 0",
            "True",
        ],
    );
}

#[test]
fn python_api_mobjecthandle() {
    aztek_init();
    handles();
}
