//! The Python API 1.0 DAG path array: begin/end walks hand back 1.0 paths.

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
cmds.polyCube(n="a")
cmds.polySphere(n="b")
a = om.MDagPathArray()
for name in ("a", "b"):
    sel = om.MSelectionList(); sel.add(name)
    path = om.MDagPath(); sel.getDagPath(0, path)
    a.append(path)
print(a.length(), [p.partialPathName() for p in a.begin()])
print([p.partialPathName() for p in a.cbegin()])
print(list(a.end()), list(a.cend()))
print([p.partialPathName() for p in a])
first = a.begin()
print(iter(first) is first, next(first).partialPathName(), type(next(first)).__module__)
empty = om.MDagPathArray()
print(list(empty.begin()), empty.length())
"#,
        &[
            "2 ['a', 'b']",
            "['a', 'b']",
            "[] []",
            "['a', 'b']",
            "True a aztek.OpenAztek",
            "[] 0",
        ],
    );
}

fn run() {
    walks();
}

#[test]
fn python_api_mdagpatharray() {
    run();
}
