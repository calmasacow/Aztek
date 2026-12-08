//! The Python API 1.0 edit iterator: construction, status, direction and the empty walk.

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

fn edits_walk() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box")
obj = om.MObject(); sel.getDependNode(0, obj)
print(om.MItEdits.SUCCESSFUL_EDITS, om.MItEdits.ALL_EDITS, om.MItEdits.kForward, om.MItEdits.kReverse)
it = om.MItEdits(obj)
print(it.isDone(), it.isReverse(), repr(it.currentEditString()), it.currentEditType(), it.removeCurrentEdit())
print(it.reset() is it, it.next() is it, it.isDone())
print(list(it), [x for x in it])
print(it.edit(), it.addRemoveAttrEdit(), it.setAttrEdit(), it.parentingEdit(), it.fcurveEdit(), it.connectDisconnectEdit())
rev = om.MItEdits(obj, "box", om.MItEdits.SUCCESSFUL_EDITS, om.MItEdits.kReverse)
print(rev.isReverse(), rev.isDone())
fwd = om.MItEdits(obj, obj, om.MItEdits.ALL_EDITS, om.MItEdits.kForward)
print(fwd.isReverse(), fwd.currentEditType())
print(om.MItEdits.className(), it.className(), type(it).__name__, type(it).__module__)
"#,
        &[
            "0 1 0 1",
            "True False '' 0 False",
            "True True True",
            "[] []",
            "None None None None None None",
            "True True",
            "False 0",
            "MItEdits MItEdits MItEdits aztek.OpenAztek",
        ],
    );
}

fn run() {
    edits_walk();
}

#[test]
fn python_api_mitedits() {
    run();
}
