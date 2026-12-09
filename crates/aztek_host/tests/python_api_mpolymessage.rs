//! The Python API 1.0 MPolyMessage: the component, topology, UV-set and colour-set callback registrations, the
//! constants and the deleted id.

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
fn python_api_mpolymessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MPolyMessage
print(m.className())
print(m.kVertexIndex, m.kEdgeIndex, m.kFaceIndex, m.kLastErrorIndex)
print(m.kUVSetAdded, m.kUVSetDeleted, m.kCurrentUVSetChanged)
print(m.kColorSetAdded, m.kColorSetDeleted, m.kCurrentColorSetChanged)
cmds.newScene()
cmds.polySphere(n="ball")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("ball", sel)
obj = om.MObject()
sel.getDependNode(0, obj)
ids = []
ids.append(m.addPolyComponentIdChangedCallback(obj, [True, True, True], 3, lambda *a: None))
ids.append(m.addPolyTopologyChangedCallback(obj, lambda *a: None))
ids.append(m.addUVSetChangedCallback(obj, lambda *a: None))
ids.append(m.addColorSetChangedCallback(obj, lambda *a: None))
print(len(ids), all(isinstance(i, int) and i > 0 for i in ids), len(set(ids)) == 4)
for i in ids:
    m.removeCallback(i)
print(m.deletedId())
for call in (lambda: m.addPolyTopologyChangedCallback(om.MObject(), lambda *a: None), lambda: m.addUVSetChangedCallback(om.MObject(), lambda *a: None)):
    try:
        call()
        print("accepted")
    except RuntimeError:
        print("bad node")
names = ["addPolyComponentIdChangedCallback", "addPolyTopologyChangedCallback", "addUVSetChangedCallback", "addColorSetChangedCallback", "deletedId", "className"]
print(all(callable(getattr(m, n)) for n in names))
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MPolyMessage",
            "0 1 2 3",
            "0 1 2",
            "0 1 2",
            "4 True True",
            "0",
            "bad node",
            "bad node",
            "True",
            "COUNT 26",
        ],
    );
}
