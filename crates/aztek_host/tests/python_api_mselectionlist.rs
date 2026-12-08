//! The Python API 1.0 selection list: intersecting it with another list.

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

fn overlaps() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box")
cmds.polySphere(n="ball")
left = om.MSelectionList()
left.add("box")
left.add("ball")
right = om.MSelectionList()
right.add("ball")
print(left.length(), right.length())
print(left.intersect(right) is left, left.length(), left.getSelectionStrings(), right.length())
print(left.getSelectionStrings() == ["ball"])
left.add("box")
left.add("box.tx")
right.add("box.tx")
left.intersect(right)
print(left.length(), left.getSelectionStrings())
v = om.MSelectionList()
v.add("box.vtx[0:2]")
w = om.MSelectionList()
w.add("box.vtx[1:3]")
v.intersect(w)
print(v.length(), v.getSelectionStrings())
none = om.MSelectionList()
v.intersect(none)
print(v.length(), v.isEmpty())
"#,
        &[
            "2 1",
            "True 1 ['ball'] 1",
            "True",
            "2 ['ball', 'box.translateX']",
            "1 ['box.vtx[1:2]']",
            "0 True",
        ],
    );
}

fn run() {
    overlaps();
}

#[test]
fn python_api_mselectionlist() {
    run();
}
