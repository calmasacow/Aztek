//! The Python API 1.0 MFnMesh: colours, UVs, blind data, normals, edges and the mesh building calls.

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
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn colours_uvs_and_blind_data() {
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnMesh(dp)
print(fn.kRGB, fn.kRGBA, fn.kUnion, fn.kDifference, fn.kIntersection, fn.kOnEdge, fn.kInternalPoint, fn.kInvalid)
print(fn.numColorSets(), fn.getColorSetNames())
print(fn.createColorSetWithName("paint"))
print(fn.getCurrentColorSetName(), fn.getColorSetNames(), fn.numColorSets())
print(fn.numColors("paint"))
fn.setColors([om.MColor(1, 0, 0, 1)] * 4, "paint")
print(fn.numColors("paint"))
c = om.MColor(); fn.getColor(0, c, "paint"); print(round(c.r, 3), round(c.a, 3))
print(fn.getColorIndex(0, 0, None, "paint"))
print(fn.hasColorChannels("paint"), fn.hasAlphaChannels("paint"), fn.getColorRepresentation("paint"), fn.isColorClamped("paint"))
fn.setIsColorClamped("paint", False); print(fn.isColorClamped("paint"))
fn.assignColor(0, 1, 0, "paint"); print(round(fn.getFaceVertexColors(None, "paint")[1].r, 3))
fn.setFaceVertexColor(om.MColor(0, 1, 0, 1), 0, 2, None, "paint")
fn.setVertexColor(om.MColor(0, 0, 1, 1), 0, None, "paint")
print(fn.getColors(None, "paint").length())
print(fn.createColorSet("paint2"), fn.currentColorSetName(), fn.getCurrentColorSetName())
print(fn.setCurrentColorSetName("paint2") is fn, fn.currentColorSetName())
fn.setColor(0, om.MColor(0.2, 0.3, 0.4, 1), "paint2")
fn.setSomeColors([1], [om.MColor(0.4, 0.5, 0.6, 1)], "paint2")
fn.setFaceColor(om.MColor(0.1, 0.2, 0.3, 1), 0)
fn.setFaceColors([om.MColor(0.3, 0.2, 0.1, 1)], [0])
fn.setFaceVertexColors([om.MColor(0.5, 0.4, 0.3, 1)], [0], [2])
fn.assignColors([0, 1, 2, 3], "paint2")
fn.setVertexColors([om.MColor(0.6, 0.5, 0.4, 1)], [1])
print(fn.getVertexColors(None, "paint2").length(), fn.getFaceVertexColorIndex(0, 0))
fn.removeFaceColors([0]); fn.removeFaceVertexColors([0], [1]); fn.removeVertexColors([2])
print(fn.deleteColorSet("paint2") is fn, "paint2" in fn.getColorSetNames())
fn.clearColors("paint"); print(round(fn.getColors(None, "paint")[0].r, 3))
print(fn.setDisplayColors(True).displayColors())
print(fn.getColorSetFamilyNames(), fn.getColorSetsInFamily("x"), fn.isColorSetPerInstance("paint"), list(fn.getAssociatedColorSetInstances("paint")))
sets, idx = fn.getConnectedShaders(0); print(len(sets), len(idx))
print(len(fn.getUVSetNames()), fn.getCurrentUVSetName())
fn.setUV(0, 0.25, 0.75); print([round(x, 3) for x in fn.getUV(0)])
print([round(x, 3) for x in fn.getPolygonUV(0, 0)])
fn.setSomeUVs([0, 1], [0.5, 0.6], [0.5, 0.6])
print([round(x, 3) for x in fn.getUV(0)], [round(x, 3) for x in fn.getUV(1)])
shells, n = fn.getUvShellsIds(); print(len(shells), n)
print(fn.isPolygonUVReversed(0))
fn.setPinUVs([0], [1.0]); print(list(fn.getPinUVs()[0]), list(fn.getPinUVs()[1]))
print([round(x, 3) for x in fn.getUVAtPoint(om.MPoint(0, 0, 0))])
ids = om.MIntArray(); pts = om.MPointArray(); fn.getPointsAtUV(ids, pts, (0.5, 0.5)); print(ids.length(), pts.length())
print(fn.intersectFaceAtUV((0.5, 0.5)))
print(len(fn.getClosestUVs((0.5, 0.5))))
n, u, v, f = fn.getAxisAtPoint(om.MPoint(0, 0, 0)); print(round(n.length(), 3), round(u.length(), 3), round(v.length(), 3), f)
print(fn.copyUVSetWithName("map1", "copy1"), fn.getFaceUVSetNames(0), fn.getUVSetFamilyNames(), list(fn.getAssociatedUVSetInstances("map1")), len(fn.getAssociatedUVSetTextures("map1")))
print(fn.getUVSetsInFamily("x"), fn.isUVSetPerInstance("map1"), fn.assignUV(0, 0, 0) is fn, fn.getPolygonUVid(0, 0))
fn.setEdgeSmoothings([0, 1], [False, True])
fn.clearUVs(); print([round(x, 3) for x in fn.getUV(0)])
print(fn.createBlindDataType(4242, ["weight", "label", "data", "flag", "blob"], ["w", "l", "d", "f", "b"], ["int", "string", "double", "boolean", "binary"]) is fn)
fn.setIntBlindData(0, om.MFn.kMeshVertComponent, 4242, "weight", 7)
print(fn.getIntBlindData(0, om.MFn.kMeshVertComponent, 4242, "weight"))
fn.setStringBlindData(0, om.MFn.kMeshVertComponent, 4242, "label", "hello")
labels = om.MStringArray(); fn.getStringBlindData(om.MFn.kMeshVertComponent, 4242, "label", om.MIntArray([0]), labels); print(labels[0])
print(fn.stringBlindDataComponentId(0, om.MFn.kMeshVertComponent, 4242, "label"))
fn.setDoubleBlindData(0, om.MFn.kMeshVertComponent, 4242, "data", 1.5)
print(round(fn.getDoubleBlindData(0, om.MFn.kMeshVertComponent, 4242, "data"), 2))
fn.setBoolBlindData(0, om.MFn.kMeshVertComponent, 4242, "flag", True)
print(fn.getBoolBlindData(0, om.MFn.kMeshVertComponent, 4242, "flag"))
fn.setFloatBlindData(1, om.MFn.kMeshVertComponent, 4242, "data", 2.5)
fn.setBinaryBlindData(0, om.MFn.kMeshVertComponent, 4242, "blob", b"\x01\x02")
bdata = om.MStringArray(); fn.getBinaryBlindData(om.MFn.kMeshVertComponent, 4242, "blob", om.MIntArray([0]), bdata); print(fn.binaryBlindDataComponentId(0, om.MFn.kMeshVertComponent, 4242, "blob"), bdata.length())
print(round(fn.getFloatBlindData(1, om.MFn.kMeshVertComponent, 4242, "data"), 2))
print(fn.hasBlindData(om.MFn.kMeshVertComponent, 4242), fn.hasBlindDataComponentId(0, om.MFn.kMeshVertComponent, 4242))
print(list(fn.getBlindDataTypes(om.MFn.kMeshVertComponent)))
print(fn.getBlindDataAttrNames(4242)[0].length(), fn.isBlindDataTypeUsed(4242))
print(fn.getFaceVertexBlindDataIndex(0, 0), fn.getBlindDataFaceVertexIndices(0)[0])
fn.clearBlindData(0, om.MFn.kMeshVertComponent, 4242, "weight"); print(fn.getIntBlindData(0, om.MFn.kMeshVertComponent, 4242, "weight") is None)
"#,
        &[
            "3 4 1 2 3 0 1 2",
            "0 []",
            "paint",
            "paint ['paint'] 1",
            "4",
            "4",
            "1.0 1.0",
            "0",
            "True True 4 True",
            "False",
            "1.0",
            "4",
            "paint2 paint2 paint2",
            "True paint2",
            "4 0",
            "True False",
            "1.0",
            "True",
            "[] [] False [0]",
            "1 1",
            "1 map1",
            "[0.25, 0.75]",
            "[0.25, 0.75]",
            "[0.5, 0.5] [0.6, 0.6]",
            "4 1",
            "False",
            "[0] [1.0]",
            "[0.75, 0.75, 0]",
            "1 1",
            "0",
            "1",
            "1.0 1.0 1.0 0",
            "copy1 ['map1'] [] [0] 0",
            "[] False True 0",
            "[0.0, 0.0]",
            "True",
            "7",
            "hello",
            "hello",
            "1.5",
            "True",
            "b'\\x01\\x02' 1",
            "2.5",
            "True True",
            "[4242]",
            "5 True",
            "0 0",
            "True",
        ],
    );
}

fn topology_normals_and_measures() {
    expect(
        r#"
cmds.polyPlane(n="a", sx=1, sy=1)
sel = om.MSelectionList(); sel.add("a"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnMesh(dp)
print(fn.componentTypeName(om.MFn.kMeshVertComponent), fn.componentTypeFromName("edge"), fn.componentTypeFromName("nope"))
print(len(fn.getRawPoints()), len(fn.getRawDoublePoints()), len(fn.getRawNormals()))
c, o = fn.getTriangleOffsets(); print(c.length(), o.length(), o[0])
fn.setCheckSamePointTwice(False); print(fn.getCheckSamePointTwice())
print(fn.setSmoothMeshDisplayOptions(om.MMeshSmoothOptions()).getSmoothMeshDisplayOptions().divisions())
print(fn.metadata(), fn.setMetadata(None), fn.validateMetadata())
fn.setEdgeSmoothing(0, False); print(fn.isEdgeSmooth(0)); fn.cleanupEdgeSmoothing()
fn.setCreaseEdges([0], [2.0]); print(list(fn.getCreaseEdges()[0]), list(fn.getCreaseEdges()[1]))
fn.setCreaseVertices([0], [1.5]); print(list(fn.getCreaseVertices()[0]), list(fn.getCreaseVertices()[1]))
fn.setInvisibleFaces([0]); print(list(fn.getInvisibleFaces())); fn.setInvisibleFaces([0], True); print(list(fn.getInvisibleFaces()))
fn.setVertexNormal(om.MVector(0, 0, 1), 0); print(fn.isNormalLocked(0)); fn.lockVertexNormals([1]); print(fn.isNormalLocked(1)); fn.unlockVertexNormals([1])
fn.setFaceVertexNormal(om.MVector(0, 1, 0), 0, 0); fn.setFaceVertexNormals([om.MVector(0, 1, 0)], [0], [1]); fn.lockFaceVertexNormals([0], [2]); fn.unlockFaceVertexNormals([0], [1])
fn.setVertexNormals([om.MVector(0, 0, 1), om.MVector(0, 0, 1)], [0, 1]); fn.setNormals([om.MVector(0, 0, 1)] * 4)
print(fn.getTangentId(0, 0), type(fn.getTangents()).__name__, fn.getFaceVertexTangent(0, 0) is not None, type(fn.getFaceVertexTangents(0)).__name__)
print(type(fn.getBinormals()).__name__, fn.getFaceVertexBinormal(0, 0) is not None, type(fn.getFaceVertexBinormals(0)).__name__, fn.isRightHandedTangent(0))
print(fn.copyUVSetWithName("map1", "map2"))
pts = om.MPointArray(); print(fn.intersect(om.MPoint(0.5, 0, 0.5), om.MVector(0, 1, 0), pts), pts.length())
fi = om.MIntArray([2, 0, 1]); ti = om.MIntArray([1, 0, 2]); fn.sortIntersectionFaceTriIds(fi, ti); print(list(fi), list(ti))
print(len(fn.cachedIntersectionAcceleratorInfo()), fn.freeCachedIntersectionAccelerator() is fn, len(om.MFnMesh.globalIntersectionAcceleratorsInfo()), om.MFnMesh.clearGlobalIntersectionAcceleratorInfo())
t = om.MIntArray(); print(om.MFnMesh.polyTriangulate(om.MFloatPointArray([om.MFloatPoint(0,0,0), om.MFloatPoint(1,0,0), om.MFloatPoint(0,1,0)]), None, 3, None, t), list(t))
print(fn.addPolygon([om.MPoint(2,0,0), om.MPoint(3,0,0), om.MPoint(3,1,0)]).isNull(), fn.numPolygons())
print(fn.addHoles(0, [om.MPoint(0.25,0.25,0), om.MPoint(0.5,0.25,0), om.MPoint(0.5,0.5,0), om.MPoint(0.25,0.5,0)], [4]), fn.getHoles()[0].length())
print(fn.numPolygons())
cp = fn.copy(fn.object()); print(not cp.isNull())
fn2 = om.MFnMesh(dp); print(fn2.copyInPlace(fn), fn2.numVertices())
print(fn.createInPlace(fn.numVertices(), fn.numPolygons(), fn.getPoints(), list(fn.getVertices()[0]), list(fn.getVertices()[1])))
print(fn.generateSmoothMesh() is not None)
cmds.polyCube(n="cut"); sel.add("cut"); dp2 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp2); g = om.MFnMesh(dp2)
g.deleteFace(0); print(g.numPolygons())
cmds.polyCube(n="del"); sel.add("del"); dp3 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp3); h = om.MFnMesh(dp3)
h.deleteEdge(0); print(h.numEdges())
cmds.polyCube(n="delv"); sel.add("delv"); dp4 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp4); i = om.MFnMesh(dp4)
i.deleteVertex(0); print(i.numVertices())
cmds.polyCube(n="sub"); sel.add("sub"); dp5 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp5); j = om.MFnMesh(dp5)
print(j.subdivideFaces([0], 1) is j, j.subdivideEdges([0], 1) is j)
cmds.polyCube(n="ext"); sel.add("ext"); dp6 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp6); k = om.MFnMesh(dp6)
print(k.extrudeFaces([0], 1, om.MVector(0,0,1)) is k, k.extrudeEdges([0], 1, om.MVector(0,1,0)) is k)
cmds.polyCube(n="dup"); sel.add("dup"); dp7 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp7); l = om.MFnMesh(dp7)
print(l.duplicateFaces([0], om.MVector(0,1,0)) is l, l.numPolygons())
cmds.polyCube(n="exf"); sel.add("exf"); dpe = om.MDagPath(); sel.getDagPath(sel.length()-1, dpe); exf = om.MFnMesh(dpe)
print(exf.extractFaces([0], om.MVector(0,1,0)) is exf, exf.numPolygons())
cmds.polyCube(n="col"); sel.add("col"); dp8 = om.MDagPath(); sel.getDagPath(sel.length()-1, dp8); m = om.MFnMesh(dp8)
print(m.collapseFaces([0]) is m, m.collapseEdges([0]) is m)
pl = om.MIntArray([0]); el = om.MIntArray([0]); ef = om.MFloatArray([0.5]); ip = om.MPointArray(); print(fn.split(pl, el, ef, ip) is fn, list(pl))
cmds.polyCube(n="bool1"); sel.add("bool1"); d1 = om.MDagPath(); sel.getDagPath(sel.length()-1, d1); b1 = om.MFnMesh(d1)
cmds.polyCube(n="bool2"); cmds.move(0.5, 0, 0, "bool2"); sel.add("bool2"); d2 = om.MDagPath(); sel.getDagPath(sel.length()-1, d2); b2 = om.MFnMesh(d2)
print(b1.booleanOp(om.MFnMesh.kDifference, b1, b2) is b1, b1.numPolygons())
cmds.polyCube(n="bool3"); sel.add("bool3"); d3 = om.MDagPath(); sel.getDagPath(sel.length()-1, d3); b3 = om.MFnMesh(d3)
cmds.polyCube(n="bool4"); sel.add("bool4"); d4 = om.MDagPath(); sel.getDagPath(sel.length()-1, d4); b4 = om.MFnMesh(d4)
print(b3.booleanOps(om.MFnMesh.kUnion, [b3, b4]) is b3, b3.numPolygons())
"#,
        &[
            "vertex 551 0",
            "12 12 12",
            "1 1 0",
            "False",
            "1",
            "None False True",
            "False",
            "[0] [2.0]",
            "[0] [1.5]",
            "[0]",
            "[]",
            "True",
            "True",
            "0 MFloatVectorArray True MFloatVectorArray",
            "MFloatVectorArray True MFloatVectorArray True",
            "map2",
            "True 1",
            "[0, 1, 2] [0, 2, 1]",
            "0 True 0 None",
            "3 [0, 1, 2]",
            "False 2",
            "True 3",
            "2",
            "True",
            "True 7",
            "True",
            "True",
            "5",
            "9",
            "7",
            "True True",
            "True True",
            "True 7",
            "True 6",
            "True True",
            "True [0]",
            "True 6",
            "True 6",
        ],
    );
}

#[test]
fn python_api_mfnmesh_members() {
    aztek_init();
    fresh();
    colours_uvs_and_blind_data();
    fresh();
    topology_normals_and_measures();
}
