//! The Python API 1.0 subdivision face iterator: the faces at the base level and at a finer level.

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
fn python_api_mitsubdface() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
pts = om.MPointArray()
for p in ((0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)):
    pts.append(om.MPoint(*p))
counts = om.MIntArray(); counts.append(4)
conn = om.MIntArray()
for i in (0, 1, 2, 3):
    conn.append(i)
sub = om.MFnSubd()
shape = sub.createBaseMesh(False, 4, 1, pts, counts, conn)
it = om.MItSubdFace(shape)
print(it.className(), it.isValid(), it.level(), it.isDone(), it.index())
it.next()
print(it.isDone())
it.reset()
print(it.isDone(), it.index())
it.setLevel(1)
print(it.level(), it.isDone(), it.index(), sub.polygonCount(1))
ids = []
while not it.isDone():
    ids.append(it.index())
    it.next()
print(len(ids), ids[0], ids[-1], sub.polygonCount(0))
print([sub.polygonIsValid(i) for i in ids], [sub.polygonVertexCount(i) for i in ids])
it.reset()
print(it.index(), it.isDone())
while not it.isDone():
    it.next()
try:
    it.index()
    print("no failure")
except RuntimeError:
    print("past the last face")
try:
    it.setLevel(1)
    it.setLevel(11)
    print("no failure")
except RuntimeError:
    print("level outside range")
it.setLevel(2)
print(it.level(), it.index() == sub.polygonCount(0) + sub.polygonCount(1), sub.polygonCount(2))
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); cube = om.MObject(); sel.getDependNode(0, cube)
try:
    om.MItSubdFace(cube)
    print("no failure")
except RuntimeError:
    print("not a subdivision surface")
"#,
        &[
            "MItSubdFace True 0 False 0",
            "True",
            "False 0",
            "1 False 1 4",
            "4 1 4 1",
            "[True, True, True, True] [4, 4, 4, 4]",
            "1 False",
            "past the last face",
            "level outside range",
            "2 True 16",
            "not a subdivision surface",
        ],
    );
}
