//! The Python API 1.0 MFnToolContext: the context node's name and the title it shows.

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
fn python_api_mfntoolcontext() {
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
f = om.MFnToolContext(obj)
print(f.name(), f.title())
print(f.type() == obj.apiType())
empty = om.MFnToolContext()
print(empty.type() == om.MFn.kInvalid)
try:
    om.MFnToolContext(om.MObject())
    print("accepted")
except RuntimeError:
    print("bad object")
names = ["name", "title", "type"]
print(all(callable(getattr(om.MFnToolContext, n)) for n in names))
print("COUNT", len([n for n in dir(om.MFnToolContext) if not n.startswith("_")]))
"#,
        &[
            "ball transform",
            "True",
            "True",
            "bad object",
            "True",
            "COUNT 0",
        ],
    );
}
