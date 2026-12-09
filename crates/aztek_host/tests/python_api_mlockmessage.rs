//! The Python API 1.0 MLockMessage: the lock enums and the node, DAG and plug lock query callbacks.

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
fn python_api_mlockmessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MLockMessage
print(m.className())
print(m.kInvalidPlug, m.kPlugLockAttr, m.kPlugUnlockAttr, m.kPlugAttrValChange, m.kPlugRemoveAttr)
print(m.kPlugRenameAttr, m.kPlugConnect, m.kPlugDisconnect, m.kLastPlug)
print(m.kInvalidDAG, m.kGroup, m.kUnGroup, m.kReparent, m.kChildReorder)
print(m.kCreateNodeInstance, m.kCreateChildInstance, m.kCreateParentInstance, m.kLastDAG)
print(m.kInvalid, m.kRename, m.kDelete, m.kLockNode, m.kUnlockNode)
print(m.kAddAttr, m.kRemoveAttr, m.kRenameAttr, m.kUnlockAttr, m.kLockAttr, m.kLast)
cmds.newScene()
cmds.polySphere(n="locked")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("locked", sel)
obj = om.MObject()
sel.getDependNode(0, obj)
path = om.MDagPath()
sel.getDagPath(0, path)
plugSel = om.MSelectionList()
plugSel.add("locked.translateX")
plug = om.MPlug()
plugSel.getPlug(0, plug)
ids = [
    m.setNodeLockQueryCallback(obj, lambda *a: None),
    m.setNodeLockDAGQueryCallback(path, lambda *a: None),
    m.setPlugLockQueryCallback(plug, lambda *a: None),
    m.setPlugLockQueryCallback(obj, lambda *a: None),
]
print(all(isinstance(i, int) and i > 0 for i in ids), len(set(ids)) == 4)
print(len(m.nodeCallbacks(obj)) == 4)
for i in ids:
    m.removeCallback(i)
print(len(m.nodeCallbacks(obj)))
try:
    m.setNodeLockQueryCallback(om.MObject(), lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad node")
try:
    m.setNodeLockDAGQueryCallback(om.MDagPath(), lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad path")
try:
    m.setPlugLockQueryCallback(om.MPlug(), lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad plug")
try:
    m.setNodeLockQueryCallback(obj, 1)
    print("accepted")
except RuntimeError:
    print("bad callback")
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MLockMessage",
            "0 1 2 3 4",
            "5 6 7 8",
            "0 1 2 3 4",
            "5 6 7 8",
            "0 1 2 3 4",
            "5 6 7 8 9 10",
            "True True",
            "True",
            "0",
            "bad node",
            "bad path",
            "bad plug",
            "bad callback",
            "COUNT 43",
        ],
    );
}
