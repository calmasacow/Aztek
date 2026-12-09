//! Closest points on a polygon mesh through the 1.0 intersector.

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
fn python_api_mmeshintersector() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyPlane(n="floor", w=2, h=2, sx=1, sy=1)
sel = om.MSelectionList()
sel.add("floor")
dp = om.MDagPath()
sel.getDagPath(0, dp)
dp.extendToShape()
it = om.MMeshIntersector()
print(it.isCreated())
print(it.create(dp.node(), om.MMatrix()) is None, it.isCreated())
pt = om.MPointOnMesh()
print(it.getClosestPoint(om.MPoint(0.25, 1.0, -0.25), pt) is None)
p = pt.getPoint()
n = pt.getNormal()
print(round(p.x, 3), round(p.y, 3), round(p.z, 3))
print(round(abs(n.y), 3), pt.faceIndex(), pt.triangleIndex())
u = [0.0]
v = [0.0]
pt.getBarycentricCoords(u, v)
print(u[0] >= 0.0 and v[0] >= 0.0 and u[0] + v[0] <= 1.000001)
empty = om.MMeshIntersector()
try:
    empty.getClosestPoint(om.MPoint(), om.MPointOnMesh())
except RuntimeError as e:
    print("mesh" in str(e))
try:
    it.getClosestPoint(om.MPoint(0.0, 5.0, 0.0), om.MPointOnMesh(), 0.5)
except RuntimeError as e:
    print("distance" in str(e))
"#,
        &["False","True True","True","0.25 0.0 -0.25","1.0 0 0","True","True","True"],
    );
}
