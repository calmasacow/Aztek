//! The Python API 1.0 MConnectDisconnectAttrEdit: the recorded connection and its empty form.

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
fn python_api_mconnectdisconnectattredit() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

e = om.MConnectDisconnectAttrEdit()
print(e.editType() == om.MEdit.kConnectDisconnectEdit, e.isConnection(), e.isApplied())
print(repr(e.srcPlugName()), repr(e.dstPlugName()), e.srcPlug().isNull(), e.dstPlug().isNull())

cmds.newScene()
cmds.createNode("transform", n="editNode")
c = om.MConnectDisconnectAttrEdit("editNode.tx", "editNode.ty", True)
print(c.srcPlugName(), c.dstPlugName(), c.isConnection())
print(c.srcPlug().isNull(), c.dstPlug().isNull(), c.hasEditData())
c.setApplied(True)
print(c.isApplied(), c.editType() == om.MEdit.kConnectDisconnectEdit)
print(om.MConnectDisconnectAttrEdit.className())
"#,
        &[
            "True False False",
            "'' '' True True",
            "editNode.translateX editNode.translateY True",
            "False False False",
            "True True",
            "MConnectDisconnectAttrEdit",
        ],
    );
}
