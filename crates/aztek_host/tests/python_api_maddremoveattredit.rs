//! The Python API 1.0 MAddRemoveAttrEdit: the node, attribute and node names, the added direction and the edit kind.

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
fn python_api_maddremoveattredit() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
cmds.polySphere(n="ball")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("ball", sel)
obj = om.MObject()
sel.getDependNode(0, obj)
e = om.MAddRemoveAttrEdit(obj, "extra", "ball", True)
print(e.node() == obj, e.attributeName(), e.nodeName(), e.isAttributeAdded())
print(e.editType() == om.MEdit.kAddRemoveAttrEdit, e.isApplied(), e.isTopLevel())
e.setApplied(True)
print(e.isApplied())
d = om.MAddRemoveAttrEdit()
print(d.node().isNull(), str(d.attributeName()), d.nodeName(), d.isAttributeAdded(), d.editType())
print(om.MAddRemoveAttrEdit.className(), e.className())
names = ["node", "attributeName", "nodeName", "isAttributeAdded", "editType"]
print(all(callable(getattr(om.MAddRemoveAttrEdit, n)) for n in names))
print("COUNT", len([n for n in dir(om.MAddRemoveAttrEdit) if not n.startswith("_")]))
"#,
        &[
            "True extra ball True",
            "True False True",
            "True",
            "True   False 3",
            "MAddRemoveAttrEdit MAddRemoveAttrEdit",
            "True",
            "COUNT 20",
        ],
    );
}
