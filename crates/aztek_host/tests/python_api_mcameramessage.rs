//! The Python API 1.0 MCameraMessage: the begin and end manipulation callbacks, their node check and removal.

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
fn python_api_mcameramessage() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

m = om.MCameraMessage
print(m.className())
cmds.newScene()
cmds.polyCube(n="box")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("box", sel)
obj = om.MObject()
sel.getDependNode(0, obj)
seen = []
one = m.addBeginManipulationCallback(obj, lambda node, cd: seen.append(("begin", cd)), "b")
two = m.addEndManipulationCallback(obj, lambda node, cd: seen.append(("end", cd)), "e")
print(isinstance(one, int) and one > 0, isinstance(two, int) and two > 0, one != two)
m.removeCallback(one)
m.removeCallback(two)
print(seen)
try:
    m.addBeginManipulationCallback(om.MObject(), lambda *a: None)
    print("accepted")
except RuntimeError:
    print("bad node")
try:
    m.addEndManipulationCallback(obj, "not callable")
except RuntimeError:
    print("bad callback")
names = ["addBeginManipulationCallback", "addEndManipulationCallback", "className", "removeCallback"]
print(all(callable(getattr(m, n)) for n in names))
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &[
            "MCameraMessage",
            "True True True",
            "[]",
            "bad node",
            "bad callback",
            "True",
            "COUNT 13",
        ],
    );
}
