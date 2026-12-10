//! Python API 1.0 rewrite, Agent 3: the mesh iterators' geometry, topology and write members, written against the
//! from-scratch classes in om1_iter_ext.py.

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
fn rewrite_iter_mesh() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyPlane(n="pl", sx=1, sy=1, w=2, h=2)
cmds.polyColorSet("pl", create=True, colorSet="paint")
cmds.polyColorPerVertex("pl.vtx[*]", rgb=(0.25, 0.5, 0.75))
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
v = om.MItMeshVertex(dp)
print(v.count(), v.index(), v.hasUVs(), v.numUVs())
print(v.numConnectedEdges(), v.numConnectedFaces(), v.onBoundary())
print(v.connectedToEdge(0), v.connectedToEdge(99), v.connectedToFace(0), v.connectedToFace(9))
print([round(x, 3) for x in v.position()])
v.setPosition(om.MPoint(1, 2, 3)); print([round(x, 3) for x in v.position()])
v.translateBy(om.MVector(1, 0, 0)); print([round(x, 3) for x in v.position()])
nv = om.MVector(); print(v.getNormal(nv) is None, round(abs(nv.y), 3))
print(v.getNormals().length(), v.getNormal(0).length() > 0)
print([round(x, 4) for x in v.getUV()], [round(x, 4) for x in v.getUV(0)])
us = om.MFloatArray(); vs = om.MFloatArray(); fs = om.MIntArray(); v.getUVs(us, vs, fs)
print(us.length(), vs.length(), fs.length())
c = om.MColor(); print(v.getColor(c) is None, round(c.r, 4), round(v.getColor().g, 4))
print(v.getConnectedVertices().length(), v.getConnectedFaces().length(), v.getConnectedEdges().length())
print(v.vertex() == v.currentItem())
prev = om.MScriptUtil(); prev.createFromInt(-1); pp = prev.asIntPtr()
print(v.setIndex(2, pp) is None, om.MScriptUtil.getInt(pp), v.index())
print(v.reset(dp) is v, v.index())
e = om.MItMeshEdge(dp)
print(e.count(), e.index(), e.index(0), e.index(1), e.vertexId(0) == e.index(0))
print([round(x, 3) for x in e.center()], [round(x, 3) for x in e.point(0)], round(e.length(), 3))
lp = om.MScriptUtil(); lp.createFromDouble(-1.0); lpp = lp.asDoublePtr()
print(e.getLength(lpp) is None, round(om.MScriptUtil.getDouble(lpp), 3))
e.setPoint(om.MPoint(0, 0, 0), 0); print([round(x, 3) for x in e.point(0)])
print(e.numConnectedFaces(), e.numConnectedEdges(), e.onBoundary(), e.connectedToFace(0), e.connectedToEdge(0))
fa = om.MIntArray(); ea = om.MIntArray(); e.getConnectedFaces(fa); e.getConnectedEdges(ea)
print(fa.length(), ea.length())
prev2 = om.MScriptUtil(); prev2.createFromInt(-1); p2 = prev2.asIntPtr()
print(e.setIndex(1, p2) is None, om.MScriptUtil.getInt(p2), e.index())
print(e.reset(dp) is e, e.index(), e.edge() == e.currentItem())
p = om.MItMeshPolygon(dp)
print(p.count(), p.index(), p.polygonVertexCount(), p.edgeCount())
print([round(x, 3) for x in p.point(0)], [round(x, 3) for x in p.center()])
pts = om.MPointArray(); p.getPoints(pts); print(pts.length())
vs2 = om.MIntArray(); p.getVertices(vs2); print(vs2.length(), p.vertexIndex(0) == vs2[0])
es = om.MIntArray(); p.getEdges(es); print(es.length())
p.setPoint(om.MPoint(1, 1, 0), 0); print([round(x, 3) for x in p.point(0)])
p.setPoints(pts); print([round(x, 3) for x in p.point(0)])
pn = om.MVector(); print(p.getNormal(pn) is None, round(abs(pn.z), 3))
nv2 = om.MVector(); print(p.getNormal(nv2, 0) is None, p.getNormals().length(), p.normalIndex(0) >= 0)
print(p.numTriangles())
tp = om.MPointArray(); ti = om.MIntArray(); print(p.getTriangle(0, tp, ti) is None, tp.length(), ti.length())
tp2 = om.MPointArray(); ti2 = om.MIntArray(); print(p.getTriangles(tp2, ti2) is None, tp2.length(), ti2.length())
tup = p.getTriangle(0); print(tup[0].length(), tup[1].length())
print(p.getConnectedFaces().length(), p.getConnectedEdges().length(), p.getConnectedVertices().length())
print(p.numConnectedFaces(), p.numConnectedEdges(), p.onBoundary())
print(p.isConnectedToFace(0), p.isConnectedToFace(9), p.isConnectedToEdge(0), p.isConnectedToVertex(0), p.isConnectedToVertex(99))
print(p.isConvex(), p.isPlanar(), p.zeroArea())
ap = om.MScriptUtil(); ap.createFromDouble(-1.0); app = ap.asDoublePtr()
print(p.getArea(app) is None, round(om.MScriptUtil.getDouble(app), 3), round(p.getArea(), 3))
prev3 = om.MScriptUtil(); prev3.createFromInt(-1); p3 = prev3.asIntPtr()
print(p.setIndex(0, p3) is None, om.MScriptUtil.getInt(p3), p.index())
print(p.updateSurface() is p, p.geomChanged() is p)
print(p.polygon() == p.currentItem())
# geometry iterator with a component
single = om.MFnSingleIndexedComponent(); comp = single.create(om.MFn.kMeshVertComponent); single.addElements([1, 3])
gi = om.MItGeometry(dp, comp)
print(gi.count(), gi.exactCount(), gi.index(), gi.positionIndex())
ids = []
while not gi.isDone():
    ids.append(gi.index()); gi.next()
print(ids, gi.isDone())
gi.reset(); print(gi.index())
print(om.MItGeometry.className(), om.MItMeshVertex.className(), om.MItMeshEdge.className(), om.MItMeshPolygon.className(), om.MItMeshFaceVertex.className())
"#,
        &[
            "4 0 True 1",
            "2 1 True",
            "True False True False",
            "[-1.0, 0.0, 1.0, 1.0]",
            "[1.0, 2.0, 3.0, 1.0]",
            "[2.0, 2.0, 3.0, 1.0]",
            "True 0.728",
            "1 True",
            "[0.0, 0.0] [0.0, 0.0]",
            "1 1 1",
            "True 0.25 0.5",
            "2 1 2",
            "True",
            "True 0 2",
            "True 0",
            "4 0 0 0 True",
            "[1.5, 1.0, 2.0, 1.0] [2.0, 2.0, 3.0, 1.0] 3.0",
            "True 3.0",
            "[0.0, 0.0, 0.0, 1.0]",
            "1 2 True True False",
            "1 2",
            "True 0 1",
            "True 0 True",
            "1 0 4 4",
            "[0.0, 0.0, 0.0, 1.0] [0.25, 0.0, -0.25, 1.0]",
            "4",
            "4 True",
            "4",
            "[1.0, 1.0, 0.0, 1.0]",
            "[0.0, 0.0, 0.0, 1.0]",
            "True 0.0",
            "True 4 True",
            "2",
            "True 3 3",
            "True 6 6",
            "3 3",
            "0 0 0",
            "0 0 True",
            "False False False True False",
            "True True False",
            "True 2.0 2.0",
            "True 0 0",
            "True True",
            "True",
            "2 2 1 1",
            "[1, 3] True",
            "1",
            "MItGeometry MItMeshVertex MItMeshEdge MItMeshPolygon MItMeshFaceVertex",
        ],
    );
}
