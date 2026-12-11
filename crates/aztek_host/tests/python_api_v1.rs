//! The Python API 1.0: maya.OpenMaya, maya.OpenMayaAnim and maya.OpenMayaMPx, with results handed back through the
//! arguments (MScriptUtil pointers, arrays and paths to fill). Python runs once per process, so one test walks through.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
}

fn paths_and_selection() {
    fresh();
    expect(
        r#"
cmds.polySphere(n="ball")
cmds.move(1, 2, 3, "ball")
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("ball", sel)
dp = om.MDagPath()
sel.getDagPath(0, dp)
print(sel.length(), dp.fullPathName(), type(dp).__module__)
obj = om.MObject()
sel.getDependNode(0, obj)
print(obj.apiType() == om.MFn.kTransform, om.MFnDependencyNode(obj).name(), om.MFnDependencyNode(obj).typeName())
shape = om.MDagPath(dp)
shape.extendToShape()
print(shape.fullPathName(), shape.apiType() == om.MFn.kMesh, dp.fullPathName())
u = om.MScriptUtil(); u.createFromInt(0); n = u.asUintPtr()
dp.numberOfShapesDirectlyBelow(n)
print(om.MScriptUtil.getUint(n))
cmds.group("ball", n="grp")
cmds.rename("ball", "orb")
print(dp.fullPathName(), dp.partialPathName(), om.MObjectHandle(dp.node()).isAlive())
p2 = om.MDagPath()
om.MDagPath.getAPathTo(obj, p2)
print(p2.fullPathName(), p2 == dp)
cmds.select("orb", "grp")
act = om.MSelectionList()
om.MGlobal.getActiveSelectionList(act)
names = []
act.getSelectionStrings(names)
print(act.length(), names)
it = om.MItSelectionList(act)
while not it.isDone():
    q = om.MDagPath(); it.getDagPath(q); print(q.partialPathName()); it.next()
"#,
        &[
            "1 |ball aztek.OpenAztek",
            "True ball transform",
            "|ball|ballShape True |ball",
            "1",
            "|grp|orb orb True",
            "|grp|orb True",
            "2 ['orb', 'grp']",
            "orb",
            "grp",
        ],
    );
}

fn transforms_and_values() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
cmds.setAttr("box.t", 1, 2, 3)
cmds.setAttr("box.rx", 90)
cmds.setAttr("box.s", 2, 2, 2)
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnTransform(dp)
print(fn.getTranslation(om.MSpace.kTransform).z, round(fn.rotation().x, 4))
s = om.MScriptUtil(); s.createFromList([0.0, 0.0, 0.0], 3); sp = s.asDoublePtr()
fn.getScale(sp)
print(om.MScriptUtil.getDoubleArrayItem(sp, 0), om.MScriptUtil.getDoubleArrayItem(sp, 2))
om.MScriptUtil.setDoubleArray(sp, 1, 5.0)
fn.setScale(sp)
print(cmds.getAttr("box.sy"))
r = om.MEulerRotation(); fn.getRotation(r); print(round(r.x, 4))
q = om.MQuaternion(); fn.getRotation(q); print(round(q.w, 4))
m = dp.inclusiveMatrix()
print(type(m).__name__, m(3, 0), m(3, 1), om.MScriptUtil.getDoubleArrayItem(m[3], 2))
tm = om.MTransformationMatrix(m)
print(tm.getTranslation(om.MSpace.kWorld).y, round(tm.eulerRotation().x, 4))
m2 = om.MMatrix()
om.MScriptUtil.createMatrixFromList([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 7, 8, 9, 1], m2)
print(m2(3, 2), (om.MPoint(1, 1, 1) * m2).x)
a = om.MIntArray()
om.MScriptUtil.createIntArrayFromList([4, 5, 6], a)
a.append(7)
print(a.length(), a[3], type(a).__name__)
v = om.MVector(1, 0, 0) ^ om.MVector(0, 1, 0)
print(v.z, type(v).__name__, isinstance(v, om.MVector))
st = om.MStatus()
print(bool(st), st.error())
om.MGlobal.setZAxisUp(True)
print(om.MGlobal.isZAxisUp(), om.MGlobal.upAxis(), cmds.upAxis(q=True, ax=True))
om.MGlobal.setYAxisUp(True)
print(om.MGlobal.isYAxisUp())
"#,
        &[
            "3.0 1.5708",
            "2.0 2.0",
            "5.0",
            "1.5708",
            "0.7071",
            "MMatrix 1.0 2.0 3.0",
            "2.0 1.5708",
            "9.0 8.0",
            "4 7 MIntArray",
            "1.0 MVector True",
            "True False",
            "True (0, 0, 1) z",
            "True",
        ],
    );
}

fn meshes() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box", sx=2, sy=2, sz=2)
cmds.move(0, 5, 0, "box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
mesh = om.MFnMesh(dp)
print(mesh.numVertices(), mesh.numPolygons(), mesh.numEdges())
pts = om.MPointArray()
mesh.getPoints(pts, om.MSpace.kWorld)
print(pts.length(), type(pts[0]).__name__, pts[0].y)
counts = om.MIntArray(); ids = om.MIntArray()
mesh.getVertices(counts, ids)
print(counts.length(), ids.length())
fv = om.MIntArray(); mesh.getPolygonVertices(0, fv); print(fv.length())
e = om.MScriptUtil(); e.createFromList([0, 0], 2); ep = e.asInt2Ptr()
mesh.getEdgeVertices(0, ep)
print(om.MScriptUtil.getInt2ArrayItem(ep, 0, 0) != om.MScriptUtil.getInt2ArrayItem(ep, 0, 1))
n = om.MVector(); mesh.getPolygonNormal(0, n, om.MSpace.kWorld); print(round(n.length(), 6))
cp = om.MPoint()
fu = om.MScriptUtil(); fu.createFromInt(-1); fp = fu.asIntPtr()
mesh.getClosestPoint(om.MPoint(0, 20, 0), cp, om.MSpace.kWorld, fp)
print(cp.y, om.MScriptUtil.getInt(fp) >= 0)
hit = om.MFloatPoint()
pu = om.MScriptUtil(); pu.createFromDouble(0.0); prm = pu.asFloatPtr()
hu = om.MScriptUtil(); hu.createFromInt(-1); hf = hu.asIntPtr()
ok = mesh.closestIntersection(om.MFloatPoint(0.1, 20, 0.1), om.MFloatVector(0, -1, 0), None, None, False, om.MSpace.kWorld, 100, False, None, hit, prm, hf, None, None, None)
print(ok, hit.y, om.MScriptUtil.getFloat(prm))
miss = mesh.closestIntersection(om.MFloatPoint(9, 20, 9), om.MFloatVector(0, -1, 0), None, None, False, om.MSpace.kWorld, 100, False, None, hit, prm, hf, None, None, None)
print(miss)
us = om.MFloatArray(); vs = om.MFloatArray(); mesh.getUVs(us, vs); print(us.length() == vs.length() and us.length() > 0)
sets = []; mesh.getUVSetNames(sets); print(sets)
for i in range(pts.length()):
    pts.set(om.MPoint(pts[i].x, pts[i].y + 1, pts[i].z), i)
mesh.setPoints(pts, om.MSpace.kWorld)
print(cmds.pointPosition("box.vtx[0]", w=True)[1])
"#,
        &[
            "26 24 48",
            "26 MPoint 4.5",
            "24 96",
            "4",
            "True",
            "1.0",
            "5.5 True",
            "True 5.5 14.5",
            "False",
            "True",
            "['map1']",
            "5.5",
        ],
    );
}

fn iterators() {
    fresh();
    expect(
        r#"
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
"#,
        &["9 24", "0 4 4 0.0", "1.0 4", "0 0 1 0.5", "['plShape']"],
    );
}

fn face_vertex_refresh() {
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=2, sy=1, ch=False)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
dp.extendToShape()
it = om.MItMeshFaceVertex(dp)
it.next()
index = it.vertexId()
point = it.position()
om.MFnMesh(dp).setPoint(index, om.MPoint(point.x, point.y + 1, point.z))
assert it.updateSurface() is None
assert it.geomChanged() is None
assert it.vertexId() == index and it.position().y == point.y + 1
assert cmds.pointPosition("pl.vtx[%d]" % index, w=True)[1] == point.y + 1
"#,
        &[],
    );
}

fn plugs_and_commands() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
loc = cmds.spaceLocator(n="drv")[0]
sel = om.MSelectionList(); sel.add("box"); o = om.MObject(); sel.getDependNode(0, o)
fn = om.MFnDependencyNode(o)
plug = fn.findPlug("translateX")
arr = om.MPlugArray()
print(plug.connectedTo(arr, True, False), arr.length())
cmds.connectAttr("drv.tx", "box.tx")
print(plug.connectedTo(arr, True, False), arr.length(), arr[0].name())
conns = om.MPlugArray(); fn.getConnections(conns); print(conns.length() >= 1)
cmds.setAttr("drv.tx", 3)
print(plug.asDouble())
attr = om.MFnAttribute(plug.attribute())
print(attr.name(), attr.isKeyable(), attr.isStorable())
r = om.MCommandResult()
om.MGlobal.executeCommand("ls -type transform box drv", r)
sa = om.MStringArray(); r.getResult(sa)
print(sa.length(), sorted(sa), r.resultType() == om.MCommandResult.kStringArray)
"#,
        &[
            "False 0",
            "True 1 drv.translateX",
            "True",
            "3.0",
            "translateX True True",
            "2 ['box', 'drv'] True",
        ],
    );
}

fn curves_and_skins() {
    fresh();
    expect(
        r#"
c = cmds.curve(n="crv", d=1, p=[(0, 0, 0), (1, 0, 0), (2, 0, 0)])
sel = om.MSelectionList(); sel.add(c); cp = om.MDagPath(); sel.getDagPath(0, cp)
fc = om.MFnNurbsCurve(cp)
cvs = om.MPointArray(); fc.getCVs(cvs, om.MSpace.kWorld)
pt = om.MPoint(); fc.getPointAtParam(1.5, pt, om.MSpace.kWorld)
pu = om.MScriptUtil(); pu.createFromDouble(0.0); pp = pu.asDoublePtr()
q = fc.closestPoint(om.MPoint(1.25, 1, 0), pp, 0.001, om.MSpace.kWorld)
print(cvs.length(), pt.x, round(q.x, 4), round(om.MScriptUtil.getDouble(pp), 4), fc.numCVs(), fc.degree())
cmds.polyCube(n="box", sy=2)
j1 = cmds.joint(p=(0, -1, 0), n="j1")
j2 = cmds.joint(p=(0, 1, 0), n="j2")
sk = cmds.skinCluster("j1", "box")[0]
sel = om.MSelectionList(); sel.add(sk); sel.add("box")
so = om.MObject(); sel.getDependNode(0, so)
bp = om.MDagPath(); sel.getDagPath(1, bp)
skin = oma.MFnSkinCluster(so)
infs = om.MDagPathArray()
print(skin.influenceObjects(infs), [infs[i].partialPathName() for i in range(infs.length())])
w = om.MDoubleArray()
u = om.MScriptUtil(); u.createFromInt(0); np = u.asUintPtr()
skin.getWeights(bp, om.MObject(), w, np)
print(w.length(), om.MScriptUtil.getUint(np), round(sum(w), 6))
w0 = om.MDoubleArray(); skin.getWeights(bp, om.MObject(), 0, w0)
print(w0.length())
"#,
        &["3 1.5 1.25 1.25 3 1", "2 ['j1', 'j2']", "24 2 12.0", "12"],
    );
}

fn name_aliases() {
    fresh();
    // MArgParser: the 1.0 names keep the M prefix; the values are the same as the 2.0 calls.
    expect(
        r#"
syntax = om.MSyntax()
syntax.addFlag("-a", "-angle", om.MSyntax.kAngle)
syntax.addFlag("-d", "-distance", om.MSyntax.kDistance)
syntax.addFlag("-t", "-time", om.MSyntax.kTime)
syntax.addArg(om.MSyntax.kAngle)
syntax.addArg(om.MSyntax.kDistance)
syntax.addArg(om.MSyntax.kTime)
args = om.MArgList(["45", "2", "5", "-a", "30", "-d", "3", "-t", "6"])
p = om.MArgParser(syntax, args)
print(round(p.commandArgumentMAngle(0).asDegrees(), 4), round(p.commandArgumentMDistance(1).asCentimeters(), 4), round(p.commandArgumentMTime(2).value, 4))
print(round(p.flagArgumentMAngle("angle", 0).asDegrees(), 4), round(p.flagArgumentMDistance("distance", 0).asCentimeters(), 4), round(p.flagArgumentMTime("time", 0).value, 4))
"#,
        &["45.0 2.0 5.0", "30.0 3.0 6.0"],
    );
    // MFnDagNode: the 1.0 setter is not the generated setIsIntermediateObject alias.
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnDagNode(dp)
print(fn.setIntermediateObject(True) is None, cmds.getAttr("boxShape.intermediateObject"))
print(fn.setIntermediateObject(False) is None, cmds.getAttr("boxShape.intermediateObject"))
"#,
        &["True True", "True False"],
    );
    // MFnNurbsSurface: degree and the Parm spelling, with its point and vector out arguments.
    expect(
        r#"
cmds.nurbsPlane(n="surf", u=2, v=2, degree=3)
sel = om.MSelectionList(); sel.add("surf"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnNurbsSurface(dp)
print(fn.degreeU(), fn.degreeV(), fn.degreeU() == fn.degreeInU(), fn.degreeV() == fn.degreeInV())
pos = om.MPoint(); du = om.MVector(); dv = om.MVector()
r = fn.getDerivativesAtParm(0.5, 0.5, pos, du, dv, om.MSpace.kWorld)
print(r is None, isinstance(pos, om.MPoint), du.length() > 0.0, dv.length() > 0.0)
"#,
        &["3 3 True True", "True True True True"],
    );
    // MItMeshFaceVertex: the reported vertId and the matching faceVertId.
    expect(
        r#"
cmds.polyPlane(n="pl", sx=2, sy=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
it = om.MItMeshFaceVertex(dp)
print(it.vertId() == it.vertexId(), it.faceVertId() == it.faceVertexId(), 0 <= it.faceVertId() < 4)
"#,
        &["True True True"],
    );
    // MItMeshPolygon: the 1.0 predicates answer for one index; the 2.0 names still return the lists.
    expect(
        r#"
cmds.polyPlane(n="pl", sx=2, sy=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
it = om.MItMeshPolygon(dp)
e = it.connectedEdges()[0]
f = it.connectedFaces()[0]
v = it.connectedVertices()[0]
print(it.isConnectedToEdge(e), it.isConnectedToEdge(-1))
print(it.isConnectedToFace(f), it.isConnectedToFace(-1))
print(it.isConnectedToVertex(v), it.isConnectedToVertex(-1))
"#,
        &["True False", "True False", "True False"],
    );
    // MQuaternion: the 1.0 getter fills the axis and the angle; the setter turns the quaternion.
    expect(
        r#"
import math
q = om.MQuaternion()
print(q.setAxisAngle(om.MVector(0, 0, 1), math.pi / 2) is None)
axis = om.MVector()
t = om.MScriptUtil(); t.createFromDouble(0.0); tp = t.asDoublePtr()
ok = q.getAxisAngle(axis, tp)
print(ok, round(axis.x, 4), round(axis.y, 4), round(axis.z, 4), round(om.MScriptUtil.getDouble(tp), 4))
print(round(q.w, 4), round(q.z, 4))
"#,
        &["True", "True 0.0 0.0 1.0 1.5708", "0.7071 0.7071"],
    );
    // MStringArray: indexOf returns -1 where the list's index raises.
    expect(
        r#"
sa = om.MStringArray()
sa.append("a"); sa.append("b")
print(sa.indexOf("b"), sa.indexOf("missing"), sa.index("a"))
"#,
        &["1 -1 0"],
    );
}

fn face_vertex_tangents_and_colours() {
    fresh();
    // MItMeshFaceVertex: tangents and binormals from the UV set, tangent ids, and colour indices.
    expect(
        r#"
cmds.polyPlane(n="pl", sx=2, sy=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
it = om.MItMeshFaceVertex(dp)
t = it.getTangent(); b = it.getBinormal(); n = om.MVector(); it.getNormal(n)
print(round(t.length(), 4), round(b.length(), 4), round(t * b, 4), round(t * n, 4))
print(it.tangentId() >= 0, it.tangentId() == it.tangentId())
print(round(it.getTangent(om.MSpace.kWorld).length(), 4), round(it.getBinormal(om.MSpace.kWorld).length(), 4))
ids = []
while not it.isDone():
    ids.append(it.tangentId()); it.next()
print(len(ids), min(ids) >= 0, len(set(ids)) <= len(ids))
p = om.MScriptUtil(); p.createFromInt(-99); ip = p.asIntPtr()
it.reset(); print(it.getColorIndex(ip) is None, om.MScriptUtil.getInt(ip))
cmds.polyColorSet("pl", create=True, colorSet="paint")
cmds.polyColorPerVertex("pl.vtx[*]", rgb=(1.0, 0.0, 0.0))
it.reset()
print(it.hasColor(), round(it.getColor().r, 4), round(it.getColor().g, 4))
ok = it.getColorIndex(ip, "paint")
print(ok is None, om.MScriptUtil.getInt(ip) == it.faceId() * 4 + it.faceVertId())
q = om.MScriptUtil(); q.createFromInt(-99); iq = q.asIntPtr()
print(it.getColorIndex(iq, "missing") is None, om.MScriptUtil.getInt(iq))
"#,
        &[
            "1.0 1.0 0.0 0.0",
            "True True",
            "1.0 1.0",
            "16 True True",
            "True -1",
            "True 1.0 0.0",
            "True True",
            "True -1",
        ],
    );
}

fn dag_colours_and_sets() {
    fresh();
    // MFnDagNode: object colour, drawing overrides and the colours the node draws in.
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnDagNode(dp)
print(fn.objectColorIndex(), fn.objectColor(), fn.objectColorType(), fn.usingObjectColor())
print(fn.setObjectColor(3) is None, fn.objectColorIndex(), fn.objectColor())
print(fn.setUseObjectColor(True) is None, fn.usingObjectColor(), fn.objectColorType() == om.MFnDagNode.kUseIndexColor)
print(fn.setObjectColorType(om.MFnDagNode.kUseRGBColor) is None, fn.objectColorType() == om.MFnDagNode.kUseRGBColor)
print(fn.setObjectColor(om.MColor(1, 0, 0)) is None, round(cmds.getAttr("boxShape.objectColorR"), 4))
print(fn.setUseObjectColor(False) is None, fn.objectColorType() == om.MFnDagNode.kUseDefaultColor)
print(fn.drawOverrideEnabled(), fn.drawOverrideIsReference(), fn.drawOverrideIsTemplate())
c = om.MColor(0.25, 0.5, 0.75); print(fn.drawOverrideColor(c), round(c.r, 4))
cmds.setAttr("boxShape.overrideEnabled", 1); cmds.setAttr("boxShape.overrideColor", 13)
print(fn.drawOverrideEnabled(), fn.drawOverrideIsReference(), fn.drawOverrideIsTemplate())
print(fn.drawOverrideColor(c), round(c.r, 4), round(c.g, 4))
cmds.setAttr("boxShape.overrideDisplayType", 2); print(fn.drawOverrideIsReference(), fn.drawOverrideIsTemplate())
cmds.setAttr("boxShape.overrideDisplayType", 1); print(fn.drawOverrideIsReference(), fn.drawOverrideIsTemplate())
cmds.setAttr("boxShape.overrideEnabled", 0); cmds.select(clear=True)
print(fn.usingHiliteColor(), 0.0 <= fn.dormantColor().r <= 1.0, 0.0 <= fn.activeColor().r <= 1.0)
cmds.select("box")
print(fn.usingHiliteColor(), round(fn.hiliteColor().r, 4), round(fn.hiliteColor().g, 4))
"#,
        &[
            "0 0 0 False",
            "True 3 3",
            "True True True",
            "True True",
            "True 1.0",
            "True True",
            "False False False",
            "False 0.25",
            "True False False",
            "True 1.0 0.0",
            "True False",
            "False True",
            "False True True",
            "True 0.3176 1.0",
        ],
    );
    // MFnDagNode: the sets a shape belongs to, whole or by component, and the renderable-only filter.
    expect(
        r#"
cmds.polyCube(n="box")
cmds.sets("boxShape", n="wholeSet")
cmds.sets("box.f[0:1]", n="faceSet")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnDagNode(dp)
sets = om.MObjectArray(); comps = om.MObjectArray()
print(fn.getConnectedSetsAndMembers(0, sets, comps, False) is None, sets.length() == comps.length(), sets.length() >= 2)
names = [om.MFnDependencyNode(sets[i]).name() for i in range(sets.length())]
print("wholeSet" in names, "faceSet" in names)
i = names.index("faceSet")
els = om.MIntArray(); om.MFnSingleIndexedComponent(comps[i]).getElements(els)
print(comps[i].isNull(), comps[i].apiType() == om.MFn.kMeshPolygonComponent, list(els))
j = names.index("wholeSet")
print(comps[j].isNull())
only = om.MObjectArray(); empty = om.MObjectArray()
fn.getConnectedSetsAndMembers(0, only, empty, True)
render = [om.MFnDependencyNode(only[k]).name() for k in range(only.length())]
print(render.count("wholeSet"), render.count("faceSet"), "initialShadingGroup" in render)
"#,
        &[
            "True True True",
            "True True",
            "False True [0, 1]",
            "True",
            "0 0 True",
        ],
    );
}

fn wrapper_aliases() {
    fresh();
    // MFnNurbsSurface: the 1.0 CV getters fill caller storage and fail as RuntimeError.
    expect(
        r#"
cmds.nurbsPlane(n="surf", u=2, v=2, degree=3)
sel = om.MSelectionList(); sel.add("surf"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnNurbsSurface(dp)
def raises(f):
    try:
        f()
        return False
    except RuntimeError:
        return True
cvs = om.MPointArray()
r = fn.getCVs(cvs)
pt = om.MPoint()
r2 = fn.getCV(1, 1, pt)
idx = 1 * fn.numCVsInV() + 1
print(r is None, r2 is None, cvs.length() > 0, isinstance(cvs[0], om.MPoint))
print(round(pt.x, 4) == round(cvs[idx].x, 4), round(pt.y, 4) == round(cvs[idx].y, 4), round(pt.z, 4) == round(cvs[idx].z, 4))
print(raises(lambda: fn.getCV(999, 0, om.MPoint())), raises(lambda: fn.getCVs(om.MIntArray())))
"#,
        &["True True True True", "True True True", "True True"],
    );
    // MPxCommand: typed getters check the stored result type; getCurrentResult checks the out array.
    expect(
        r#"
import maya.OpenMayaMPx as mpx
def raises(f):
    try:
        f()
        return False
    except RuntimeError:
        return True
mpx.MPxCommand.clearResult()
mpx.MPxCommand.setResult(7)
print(mpx.MPxCommand.currentIntResult())
print(raises(mpx.MPxCommand.currentDoubleResult), raises(mpx.MPxCommand.currentStringResult), raises(lambda: mpx.MPxCommand.getCurrentResult(om.MIntArray())))
mpx.MPxCommand.setResult(2.5)
print(mpx.MPxCommand.currentDoubleResult(), raises(mpx.MPxCommand.currentIntResult))
mpx.MPxCommand.setResult("hello")
print(mpx.MPxCommand.currentStringResult(), raises(mpx.MPxCommand.currentIntResult))
mpx.MPxCommand.setResult([1, 2, 3])
ints = om.MIntArray()
print(mpx.MPxCommand.getCurrentResult(ints) is None, list(ints), raises(mpx.MPxCommand.currentIntResult))
doubles = om.MDoubleArray([9.0])
print(raises(lambda: mpx.MPxCommand.getCurrentResult(doubles)), list(doubles))
mpx.MPxCommand.setResult([1.5, 2.5])
d2 = om.MDoubleArray()
print(mpx.MPxCommand.getCurrentResult(d2) is None, list(d2))
mpx.MPxCommand.setResult(["a", "b"])
sa = om.MStringArray()
print(mpx.MPxCommand.getCurrentResult(sa) is None, list(sa), raises(mpx.MPxCommand.currentStringResult))
"#,
        &[
            "7",
            "True True True",
            "2.5 True",
            "hello True",
            "True [1, 2, 3] True",
            "True [9.0]",
            "True [1.5, 2.5]",
            "True ['a', 'b'] True",
        ],
    );
}

fn plugins() {
    let dir = std::env::temp_dir().join(format!("aztek_om1_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("helloV1.py"),
        r#"
import maya.OpenMaya as OpenMaya
import maya.OpenMayaMPx as OpenMayaMPx

kId = OpenMaya.MTypeId(0x8700A)


class HelloCmd(OpenMayaMPx.MPxCommand):
    def __init__(self):
        OpenMayaMPx.MPxCommand.__init__(self)

    def doIt(self, args):
        n = args.asInt(0) if args.length() else 1
        self.setResult("hello x%d" % n)


def cmdCreator():
    return OpenMayaMPx.asMPxPtr(HelloCmd())


class AddOne(OpenMayaMPx.MPxNode):
    aIn = OpenMaya.MObject()
    aOut = OpenMaya.MObject()

    def __init__(self):
        OpenMayaMPx.MPxNode.__init__(self)

    def compute(self, plug, data):
        if plug == AddOne.aOut:
            v = data.inputValue(AddOne.aIn).asFloat()
            data.outputValue(AddOne.aOut).setFloat(v + 1.0)
            data.setClean(plug)
        else:
            return OpenMaya.kUnknownParameter


def nodeCreator():
    return OpenMayaMPx.asMPxPtr(AddOne())


def nodeInit():
    n = OpenMaya.MFnNumericAttribute()
    AddOne.aIn = n.create("input", "in", OpenMaya.MFnNumericData.kFloat, 0.0)
    n.setKeyable(True)
    AddOne.aOut = n.create("output", "out", OpenMaya.MFnNumericData.kFloat, 0.0)
    n.setWritable(False)
    n.setStorable(False)
    AddOne.addAttribute(AddOne.aIn)
    AddOne.addAttribute(AddOne.aOut)
    AddOne.attributeAffects(AddOne.aIn, AddOne.aOut)


def initializePlugin(mobject):
    p = OpenMayaMPx.MFnPlugin(mobject, "Tester", "1.0", "Any")
    p.registerCommand("helloV1", cmdCreator)
    p.registerNode("addOneV1", kId, nodeCreator, nodeInit)


def uninitializePlugin(mobject):
    p = OpenMayaMPx.MFnPlugin(mobject)
    p.deregisterCommand("helloV1")
    p.deregisterNode(kId)
"#,
    )
    .unwrap();
    let dirs = dir.to_str().unwrap().replace('\\', "/");
    fresh();
    expect(
        &format!(
            r#"
import os
os.environ["AZTEK_PLUG_IN_PATH"] = "{dirs}"
print(cmds.loadPlugin("helloV1"), cmds.pluginInfo("helloV1", q=True, vendor=True))
print(cmds.helloV1(3), cmds.helloV1())
n = cmds.createNode("addOneV1")
cmds.setAttr(n + ".input", 4.5)
print(cmds.getAttr(n + ".output"))
cmds.delete(n)
cmds.unloadPlugin("helloV1")
print(cmds.pluginInfo("helloV1", q=True, loaded=True))
"#
        ),
        &["['helloV1'] Tester", "hello x3 hello x1", "5.5", "False"],
    );
}

#[test]
fn python_api_v1() {
    aztek_init();
    expect("import maya.OpenMaya as a, maya.api.OpenMaya as b\nprint(issubclass(a.MDagPath, b.MDagPath), a.MDagPath is b.MDagPath)", &["False False"]);
    paths_and_selection();
    transforms_and_values();
    meshes();
    iterators();
    face_vertex_refresh();
    plugs_and_commands();
    curves_and_skins();
    name_aliases();
    face_vertex_tangents_and_colours();
    dag_colours_and_sets();
    wrapper_aliases();
    plugins();
}
