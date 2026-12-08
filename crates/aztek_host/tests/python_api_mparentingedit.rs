//! The Python API 1.0 MParentingEdit: the recorded re-parenting and its empty form.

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
fn python_api_mparentingedit() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

e = om.MParentingEdit()
print(e.editType() == om.MEdit.kParentEdit, repr(e.parentedObjectName()), repr(e.parentName()))
print(e.parentedObject().isNull(), e.parent().isNull())

cmds.newScene()
cmds.createNode("transform", n="movedChild")
cmds.createNode("transform", n="newParent")
p = om.MParentingEdit("movedChild", "newParent")
print(p.parentedObjectName(), p.parentName())
print(p.parentedObject().isNull(), p.parent().isNull())
print(p.isTopLevel(), p.matches(None))
print(om.MParentingEdit.className())
"#,
        &[
            "True '' ''",
            "True True",
            "movedChild newParent",
            "False False",
            "True False",
            "MParentingEdit",
        ],
    );
}
