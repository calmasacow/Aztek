//! maya.OpenMaya.MItSubdEdge: walking a subdivision surface's edges, their sharpness and boundaries.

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
fn python_api_mitsubdedge() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
pts = om.MPointArray()
for p in [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)]:
    pts.append(om.MPoint(*p))
counts = om.MIntArray(); counts.append(4)
conn = om.MIntArray()
for i in (0, 1, 2, 3):
    conn.append(i)
sub = om.MFnSubd()
shp = sub.createBaseMesh(False, 4, 1, pts, counts, conn)
it = om.MItSubdEdge(shp)
print(it.isValid(), it.isDone(), it.level(), it.index(), om.MItSubdEdge.className())
ids = []
while not it.isDone():
    ids.append((it.index(), it.isSharp(), it.isBoundary()))
    it.next()
print(len(ids), ids)
it.reset()
print(it.index(), it.isSharp())
it.setSharpness(True)
print(it.isSharp(), sub.edgeIsCreased(0))
it.setSharpness(False)
print(it.isSharp(), sub.edgeIsCreased(0))
it.setLevel(1)
print(it.level(), it.index(), it.isDone())
ids = []
while not it.isDone():
    ids.append(it.index())
    it.next()
print(len(ids), ids[:3], ids[-1])
bad = om.MItSubdEdge(om.MObject())
print(bad.isValid(), bad.isDone(), bad.isSharp(), bad.isBoundary())
ret = om.MScriptUtil(); ret.createFromInt(-1); p = ret.asIntPtr()
ok = om.MItSubdEdge(shp, p)
print(om.MScriptUtil.getInt(p), ok.isValid())
"#,
        &[
            "True False 0 0 MItSubdEdge",
            "4 [(0, False, True), (1, False, True), (2, False, True), (3, False, True)]",
            "0 False",
            "True True",
            "False False",
            "1 4 False",
            "12 [4, 5, 6] 15",
            "False True False False",
            "0 True",
        ],
    );
}
