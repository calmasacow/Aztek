//! The Python API 1.0 mesh edge iterator: smoothing, the current edge object and a refreshed mesh.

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

fn smoothing() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyPlane(n="pl", sx=1, sy=1, w=2, h=2)
sel = om.MSelectionList(); sel.add("pl")
dp = om.MDagPath(); sel.getDagPath(0, dp)
it = om.MItMeshEdge(dp)
print(it.count(), it.index(), it.isSmooth())
print(it.edge().apiType() == om.MFn.kMeshEdgeComponent)
print(it.cleanupSmoothing() is it, it.isSmooth())
it.setSmoothing(False)
print(it.isSmooth())
it.setSmoothing()
print(it.isSmooth())
for i in range(it.count()):
    it.setIndex(i)
    it.setSmoothing(False)
print([it.isSmooth() for i in range(it.count())][0])
it.cleanupSmoothing()
print(it.isSmooth())
print(it.geomChanged() is it, it.updateSurface() is it, it.next() is it)
"#,
        &[
            "4 0 True",
            "True",
            "True True",
            "False",
            "True",
            "False",
            "True",
            "True True True",
        ],
    );
}

fn run() {
    smoothing();
}

#[test]
fn python_api_mitmeshedge() {
    run();
}
