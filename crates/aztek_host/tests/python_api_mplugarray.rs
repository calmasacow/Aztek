//! The Python API 1.0 plug array: begin/end walks hand back 1.0 plugs.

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

fn walks() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box")
obj = om.MObject(); sel.getDependNode(0, obj)
fn = om.MFnDependencyNode(obj)
a = om.MPlugArray()
a.append(fn.findPlug("tx"))
a.append(fn.findPlug("ty"))
a.append(fn.findPlug("tz"))
print(a.length(), [p.name() for p in a.begin()])
print([p.name() for p in a.cbegin()])
print(list(a.end()), list(a.cend()))
print([p.name() for p in a])
first = a.begin()
print(iter(first) is first, next(first).name(), type(next(first)).__module__)
empty = om.MPlugArray()
print(list(empty.begin()), empty.length())
a.clear()
print(list(a.begin()), list(a.cbegin()))
"#,
        &[
            "3 ['box.translateX', 'box.translateY', 'box.translateZ']",
            "['box.translateX', 'box.translateY', 'box.translateZ']",
            "[] []",
            "['box.translateX', 'box.translateY', 'box.translateZ']",
            "True box.translateX aztek.OpenAztek",
            "[] 0",
            "[] []",
        ],
    );
}

fn run() {
    walks();
}

#[test]
fn python_api_mplugarray() {
    run();
}
