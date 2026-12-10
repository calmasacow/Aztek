//! Phase 2, Agent B2: MModelMessage rewritten from the C++ reference on the 1.0 message registry.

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
fn rewrite_phase2_mmodelmessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MModelMessage
print(m.className(), m.kActiveListModified, m.__module__)
print(issubclass(m, om.MMessage))
names = ["addCallback", "addBeforeDuplicateCallback", "addAfterDuplicateCallback",
         "addNodeAddedToModelCallback", "addNodeRemovedFromModelCallback", "className"]
print(all(callable(getattr(m, n)) for n in names), "kActiveListModified" in dir(m))
import aztek.api.OpenMaya as om2
print(not issubclass(m, om2.MModelMessage), all(c.__module__ == "aztek.OpenAztek" for c in m.__mro__ if c is not object))

cmds.newScene()
cmds.polyCube(n="cube")

seen = []
active = m.addCallback(m.kActiveListModified, lambda cd: seen.append(cd), "sel")
cmds.select(clear=True)
cmds.flushIdleQueue()
m.removeCallback(active)
print("active", seen)
cmds.select("cube")
cmds.flushIdleQueue()
print("active stopped", seen)

order = []
before = m.addBeforeDuplicateCallback(lambda cd: order.append(("before", cd)), "b")
after = m.addAfterDuplicateCallback(lambda cd: order.append(("after", cd)), "a")
cmds.duplicate("cube", n="cube2")
m.removeCallback(before)
m.removeCallback(after)
print("duplicate", order)
cmds.duplicate("cube", n="cube3")
print("duplicate stopped", len(order))

sel = om.MSelectionList(); sel.add("cube2"); obj = om.MObject(); sel.getDependNode(0, obj)
removed = []
rid = m.addNodeRemovedFromModelCallback(obj, lambda node, cd: removed.append((node._id, cd)), "rm")
print("registered", rid in om.MMessage.nodeCallbacks(obj))
cmds.delete("cube2")
print("removed", len(removed), removed[0][1] if removed else None, (removed[0][0] == obj._id) if removed else None)
m.removeCallback(rid)
cmds.delete("cube3")
print("removed stopped", len(removed))

sel.add("cube"); obj2 = om.MObject(); sel.getDependNode(0, obj2)
added = []
aid = m.addNodeAddedToModelCallback(obj2, lambda node, cd: added.append((node._id, cd)), "add")
cmds.polyCube(n="other")
print("added other node", len(added))
m.removeCallback(aid)

try:
    m.addCallback(7, lambda *a: None)
    print("bad message accepted")
except RuntimeError:
    print("bad message")
try:
    m.addNodeAddedToModelCallback(om.MObject(), lambda *a: None)
    print("bad node accepted")
except RuntimeError:
    print("bad node")
"#,
        &[
            "MModelMessage 0 aztek.OpenAztek",
            "True",
            "True True",
            "True True",
            "active ['sel']",
            "active stopped ['sel']",
            "duplicate [('before', 'b'), ('after', 'a')]",
            "duplicate stopped 2",
            "registered True",
            "removed 1 rm True",
            "removed stopped 1",
            "added other node 0",
            "bad message",
            "bad node",
        ],
    );
}
