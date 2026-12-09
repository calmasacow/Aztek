//! The Python API 1.0 MModelMessage: the active-list callback, the before and after duplicate callbacks, and the node
//! added to and removed from the model callbacks.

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
fn python_api_mmodelmessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MModelMessage
print(m.className(), m.kActiveListModified)
cmds.newScene()
cmds.polySphere(n="ball")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("ball", sel)
obj = om.MObject()
sel.getDependNode(0, obj)
seen = []
one = m.addCallback(m.kActiveListModified, lambda *a: seen.append("active"))
two = m.addNodeAddedToModelCallback(obj, lambda node, cd: seen.append(("added", cd)), "add")
three = m.addNodeRemovedFromModelCallback(obj, lambda node, cd: seen.append(("removed", cd)), "rem")
four = m.addBeforeDuplicateCallback(lambda *a: seen.append("before"))
five = m.addAfterDuplicateCallback(lambda *a: seen.append("after"))
print(all(isinstance(i, int) and i > 0 for i in (one, two, three, four, five)), len({one, two, three, four, five}) == 5)
for i in (one, two, three, four, five):
    m.removeCallback(i)
try:
    m.addCallback(9, lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad message")
try:
    m.addNodeAddedToModelCallback(om.MObject(), lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad node")
print(len(seen))
names = ["addCallback", "addBeforeDuplicateCallback", "addAfterDuplicateCallback", "addNodeAddedToModelCallback", "addNodeRemovedFromModelCallback", "className"]
print(all(callable(getattr(m, n)) for n in names))
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MModelMessage 0",
            "True True",
            "bad message",
            "bad node",
            "0",
            "True",
            "COUNT 17",
        ],
    );
}
