//! The Python API 1.0 subdivision surface function set: a base cage, its finer levels, edits, creases and tessellation.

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
fn python_api_mfnsubd() {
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
print(sub.type() == om.MFn.kSubdiv, sub.className(), sub.object() == shp)
print(sub.vertexCount(), sub.edgeCount(), sub.polygonCount())
print(sub.vertexCount(1), sub.edgeCount(1), sub.polygonCount(1))
print(sub.levelMaxCurrent(), sub.levelMaxAllowed())
print(sub.vertexIdFromBaseVertexIndex(2), sub.vertexBaseIndexFromVertexId(2), sub.vertexBaseIndexFromVertexId(4))
print(sub.vertexIsValid(3), sub.vertexIsValid(99), sub.edgeIsValid(0), sub.edgeIsValid(99), sub.polygonIsValid(0), sub.polygonIsValid(9))
p = om.MPoint(); sub.vertexPositionGet(1, p); print(round(p.x, 3), round(p.y, 3))
n = om.MVector(); sub.vertexNormal(0, n); print(round(n.x, 3), round(n.y, 3), round(n.z, 3))
a = om.MIntArray(); sub.vertexAdjacentVertices(0, a); print(list(a))
e = om.MIntArray(); sub.vertexIncidentEdges(0, e); print(sorted(list(e)))
q = om.MIntArray(); sub.vertexIncidentPolygons(0, q); print(list(q))
print(sub.vertexValence(0), sub.vertexIsBoundary(0), sub.edgeIsBoundary(0))
ch = om.MIntArray(); sub.vertexChildren(0, ch); print(len(list(ch)))
pc = om.MIntArray(); sub.polygonChildren(0, pc); print(len(list(pc)))
sub.levelFullySubdivideTo(2)
print(sub.vertexCount(2), sub.edgeCount(2), sub.polygonCount(2))
vid = sub.vertexCount(0)
sub.vertexEditSet(vid, om.MVector(0.1, 0.2, 0.3), True)
print(sub.editsPending())
p = om.MPoint(); sub.vertexPositionGet(vid, p)
pn = om.MPoint(); sub.vertexPositionGetNoEdit(vid, pn)
print(round(p.x - pn.x, 3), round(p.y - pn.y, 3), round(p.z - pn.z, 3))
ids = om.MIntArray(); offs = om.MVectorArray()
print(sub.vertexEditsGetAllNonBase(ids, offs), list(ids), offs.length())
sub.vertexEditsClearAllNonBase(); print(sub.editsPending())
sub.vertexPositionSet(0, om.MPoint(0.25, 0.0, 0.0), False)
p = om.MPoint(); sub.vertexPositionGet(0, p); print(round(p.x, 3))
cv = om.MIntArray(); ce = om.MIntArray()
sub.vertexSetCrease(0, True); sub.creasesGetAll(cv, ce); print(list(cv), list(ce))
sub.vertexSetCrease(0, False); print(sub.vertexIsCreased(0))
u = om.MFloatArray(); vv = om.MFloatArray()
for x in (0.0, 0.25, 0.5, 0.75):
    u.append(x); vv.append(x)
sub.polygonSetVertexUVs(0, u, vv)
cu = om.MFloatArray(); cvv = om.MFloatArray(); sub.polygonGetVertexUVs(0, cu, cvv)
print(sub.polygonHasVertexUVs(0), list(cu))
center_u = om.MScriptUtil(); center_u.createFromDouble(0); pu = center_u.asDoublePtr()
center_v = om.MScriptUtil(); center_v.createFromDouble(0); pv = center_v.asDoublePtr()
sub.polygonGetCenterUV(0, pu, pv)
print(round(om.MScriptUtil.getDouble(pu), 3), round(om.MScriptUtil.getDouble(pv), 3))
pos = om.MPoint(); nrm = om.MVector()
sub.evaluatePosition(0, 0.5, 0.5, True, pos)
sub.evaluateNormal(0, 0.5, 0.5, True, nrm)
print(round(pos.x, 3), round(pos.y, 3), round(nrm.z, 3))
spline = om.MPointArray(); print(sub.getCubicSpline(0, spline), spline.length())
made = sub.tesselate(True, 2, 1)
print(om.MFnMesh(made).numVertices(), om.MFnMesh(made).numPolygons())
copy = sub.copy(shp); print(om.MFnMesh(copy).numVertices())
cage = sub.collapse(1, False); print(om.MFnMesh(cage).numVertices())
nurbs = om.MObjectArray(); print(sub.convertToNurbs(nurbs), nurbs.length())
print(sub.updateSubdSurface())
"#,
        &[
            "True MFnSubd True",
            "4 4 1",
            "9 12 4",
            "1 10",
            "2 2 -1",
            "True False True False True False",
            "1.0 0.0",
            "0.0 0.0 1.0",
            "[1, 3]",
            "[0, 3]",
            "[0]",
            "2 True True",
            "4",
            "4",
            "25 40 16",
            "1",
            "0.1 0.2 0.3",
            "0 [4] 1",
            "0",
            "0.25",
            "[0] []",
            "False",
            "True [0.0, 0.25, 0.5, 0.75]",
            "0.375 0.375",
            "0.562 0.5 1.0",
            "True 16",
            "25 16",
            "4",
            "9",
            "1 0",
            "0",
        ],
    );
}
