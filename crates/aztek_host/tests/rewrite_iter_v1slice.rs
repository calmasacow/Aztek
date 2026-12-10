//! Python API 1.0 rewrite, Agent 3: the iterator slice of python_api_v1, run against the from-scratch classes in
//! om1_iter_ext.py so the integration behaviour matches what the 1.0 suite already expects.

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
fn rewrite_iter_v1slice() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyPlane(n="pl", sx=2, sy=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
it = om.MItMeshVertex(dp)
total = 0
while not it.isDone():
    conn = om.MIntArray()
    it.getConnectedVertices(conn)
    total += conn.length()
    it.next()
print(it.count(), total)
pu = om.MScriptUtil(); pu.createFromInt(0); prev = pu.asIntPtr()
it.reset(); it.setIndex(4, prev)
c = om.MScriptUtil(); c.createFromInt(0); cp = c.asIntPtr()
it.numConnectedEdges(cp)
print(om.MScriptUtil.getInt(prev), it.index(), om.MScriptUtil.getInt(cp), it.position().x)
pit = om.MItMeshPolygon(dp)
a = om.MScriptUtil(); a.createFromDouble(0.0); ap = a.asDoublePtr()
area = 0.0
while not pit.isDone():
    pit.getArea(ap); area += om.MScriptUtil.getDouble(ap)
    vs = om.MIntArray(); pit.getVertices(vs)
    pit.next()
print(round(area, 6), vs.length())
eit = om.MItMeshEdge(dp)
l = om.MScriptUtil(); l.createFromDouble(0.0); lp = l.asDoublePtr()
eit.getLength(lp)
print(eit.index(), eit.index(0), eit.index(1), om.MScriptUtil.getDouble(lp))
dit = om.MItDag(om.MItDag.kDepthFirst, om.MFn.kMesh)
found = []
while not dit.isDone():
    p = om.MDagPath(); dit.getPath(p); found.append(p.partialPathName()); dit.next()
print(found)
cmds.polyPlane(n="pl2", sx=2, sy=1, ch=False)
sel2 = om.MSelectionList(); sel2.add("pl2"); dp2 = om.MDagPath(); sel2.getDagPath(0, dp2); dp2.extendToShape()
it2 = om.MItMeshFaceVertex(dp2)
it2.next()
index = it2.vertexId()
point = it2.position()
om.MFnMesh(dp2).setPoint(index, om.MPoint(point.x, point.y + 1, point.z))
assert it2.updateSurface() is None
assert it2.geomChanged() is None
assert it2.vertexId() == index and it2.position().y == point.y + 1
assert cmds.pointPosition("pl2.vtx[%d]" % index, w=True)[1] == point.y + 1
print("refreshed")
"#,
        &["9 24", "0 4 4 0.0", "1.0 4", "0 0 1 0.5", "['plShape']", "refreshed"],
    );
}
