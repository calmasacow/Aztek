//! maya.OpenMaya.MItDag: the traversal type and the under-world flag.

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

fn traversal() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="cube")
cmds.group("cube", n="grp")
it = om.MItDag(om.MItDag.kDepthFirst)
print(it.getType(), om.MItDag.kDepthFirst)
print(it.willTraverseUnderWorld())
print(it.traverseUnderWorld(True), it.willTraverseUnderWorld())
print(it.traverseUnderWorld(False), it.willTraverseUnderWorld())
it2 = om.MItDag(om.MItDag.kBreadthFirst)
print(it2.getType(), om.MItDag.kBreadthFirst)
before = []
while not it.isDone():
    before.append(it.partialPathName())
    it.next()
print(before)
print(it.getType())
it.reset(None, om.MItDag.kBreadthFirst, om.MFn.kInvalid)
print(it.getType(), it.willTraverseUnderWorld())
it.traverseUnderWorld(True)
after = []
while not it.isDone():
    after.append(it.partialPathName())
    it.next()
print(after)
print(it2.getType(), it2.willTraverseUnderWorld())
print(om.MItDag.kInvalidType, om.MItDag.kDepthFirst, om.MItDag.kBreadthFirst)
"#,
        &[
            "1 1",
            "False",
            "None True",
            "None False",
            "2 2",
            "['persp', 'perspShape', 'top', 'topShape', 'front', 'frontShape', 'side', 'sideShape', 'grp', 'cube', 'cubeShape']",
            "1",
            "2 False",
            "['persp', 'top', 'front', 'side', 'grp', 'perspShape', 'topShape', 'frontShape', 'sideShape', 'cube', 'cubeShape']",
            "2 False",
            "0 1 2",
        ],
    );
}

#[test]
fn python_api_mitdag() {
    aztek_init();
    traversal();
}
