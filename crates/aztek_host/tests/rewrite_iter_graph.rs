//! Python API 1.0 rewrite, Agent 3: the graph, selection and geometry iterators, written against the from-scratch
//! classes in om1_iter_ext.py.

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
fn rewrite_iter_graph() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box")
cmds.group("box", n="grp")
it = om.MItDag(om.MItDag.kDepthFirst)
print(it.getType(), it.traversalType(), it.isDone(), it.root().apiType() == om.MFn.kWorld)
print(it.depth(), it.partialPathName(), it.fullPathName(), it.instanceCount(), it.isInstanced())
p = om.MDagPath(); print(it.getPath(p) is None, p.partialPathName())
print(it.item().hasFn(om.MFn.kTransform))
paths = om.MDagPathArray(); print(it.getAllPaths(paths) is None, paths.length(), paths[0].partialPathName())
it.prune(); it.next()
m = om.MItDag(om.MItDag.kDepthFirst, om.MFn.kMesh)
print(m.partialPathName(), m.getPath().partialPathName(), m.currentItem().hasFn(om.MFn.kMesh))
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
r = om.MItDag(); print(r.reset(dp, om.MItDag.kDepthFirst, om.MFn.kInvalid) is r)
names = []
while not r.isDone():
    names.append(r.partialPathName()); r.next()
print(names)
dn = om.MItDependencyNodes(om.MFn.kMesh)
names = []
while not dn.isDone():
    names.append(om.MFnDependencyNode(dn.thisNode()).name()); dn.next()
print(len(names) >= 1)
print(dn.reset(om.MFn.kTransform) is dn, dn.item().hasFn(om.MFn.kTransform))
selb = om.MSelectionList(); selb.add("box"); box = om.MObject(); selb.getDependNode(0, box)
g = om.MItDependencyGraph(box, om.MFn.kInvalid, om.MItDependencyGraph.kDownstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kNodeLevel)
print(g.currentNode().hasFn(om.MFn.kTransform), g.rootNode().hasFn(om.MFn.kTransform), g.thisNode().hasFn(om.MFn.kTransform))
print(g.isDone(), g.nodeDepth(), g.currentPlug().isNull())
nodes = om.MObjectArray(); plugs = om.MPlugArray()
print(g.getNodesVisited(nodes) is None, g.getNodesVisited().length() >= 1, g.getPlugsVisited(plugs) is None)
np = om.MObjectArray(); pp = om.MPlugArray()
print(g.getNodePath(np) is None, np.length() >= 1, g.getPlugPath(pp) is None)
print(g.currentFilter() == om.MFn.kInvalid, g.setCurrentFilter(om.MFn.kMesh) is None, g.currentFilter() == om.MFn.kMesh, g.resetFilter() is None)
print(g.enablePruningOnFilter() is None, g.isPruningOnFilter(), g.disablePruningOnFilter() is None)
print(g.setTraversalOverWorldSpaceDependents(True) is None, g.isTraversingOverWorldSpaceDependents())
print(g.currentRelationship() == om.MItDependencyGraph.kDependsOn, g.setCurrentRelationship(om.MItDependencyGraph.kConnectedTo) is None, g.currentRelationship() == om.MItDependencyGraph.kConnectedTo)
print(g.toggleDirection() is None, g.isDirectionDownStream() == False, g.toggleTraversal() is None, g.isTraversalDepthFirst() == False)
print(g.toggleLevel() is None, g.atNodeLevel() == False)
g.reset(); g.prune(); g.next()
g.resetTo(box, om.MFn.kInvalid, om.MItDependencyGraph.kUpstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kNodeLevel)
print(om.MFnDependencyNode(g.thisNode()).name())
plug = om.MFnDependencyNode(box).findPlug("translateX")
gp = om.MItDependencyGraph(plug)
print(gp.currentLevel() == om.MItDependencyGraph.kPlugLevel, gp.thisPlug().name(), gp.rootPlug().name())
print([p.name() for p in gp.getPlugPath()])
gp.next()
print(gp.isDone(), gp.previousPlug().name())
sel2 = om.MSelectionList(); sel2.add("box"); sel2.add("box.vtx[0:1]"); sel2.add("box.tx")
sl = om.MItSelectionList(sel2)
print(sl.isDone())
while not sl.isDone():
    print(sl.itemType(), sl.hasComponents(), sl.getStrings(), sl.getDependNode().hasFn(om.MFn.kTransform))
    sl.next()
sl.setFilter(om.MFn.kMeshVertComponent)
print(sl.isDone() == False, sl.hasComponents(), sl.getComponent().apiType() == om.MFn.kMeshVertComponent)
dpout = om.MDagPath(); compout = om.MObject()
print(sl.getDagPath(dpout, compout) is None, dpout.isValid(), compout.apiType() == om.MFn.kMeshVertComponent)
sl.next(); print(sl.isDone())
sel3 = om.MSelectionList(); sel3.add("box.tx")
sp = om.MItSelectionList(sel3)
print(sp.itemType() == om.MItSelectionList.kPlugSelectionItem, sp.getPlug().name())
ss = om.MStringArray(); print(sp.getStrings(ss) is None, list(ss))
obj = om.MObject(); print(sp.reset() is sp, sp.getDependNode(obj) is None, obj.hasFn(om.MFn.kTransform))
e = om.MItEdits(box, "box", om.MItEdits.SUCCESSFUL_EDITS, om.MItEdits.kReverse)
print(e.isReverse(), e.isDone(), list(e))
print(om.MItEdits.className(), om.MItInstancer.className(), om.MItSelectionList.className())
inst = om.MItInstancer(); print(inst.isDone(), inst.reset() is None, inst.next() is None, inst.nextParticle() is None, inst.nextInstancer() is None)
print(inst.instancer().isNull(), inst.instancerPath().isValid(), inst.path().isValid(), inst.instancerId(), inst.particleId(), inst.pathId())
print(inst.matrix()(0, 0), inst.matrix()(3, 3))
gi = om.MItGeometry(dp)
print(gi.count(), gi.exactCount(), gi.index(), gi.positionIndex(), gi.isDone())
print(gi.currentItem().apiType() == om.MFn.kMeshVertComponent, gi.component().apiType() == om.MFn.kMeshVertComponent)
gp0 = gi.position(); print(round(gp0.x, 4), round(gp0.y, 4))
print(gi.setPosition(om.MPoint(1, 2, 3)) is gi, round(gi.position().x, 4), round(gi.position().y, 4))
print(gi.normal().length() > 0, gi.weight() is not None)
pa = om.MPointArray(); print(gi.allPositions(pa) is None, pa.length() == gi.count())
gi.setAllPositions(pa); print(round(gi.allPositions()[0].x, 4) == round(pa[0].x, 4))
print(gi.next() is gi, gi.reset() is gi, gi.isDone())
cmds.polyPlane(n="pl", sx=2, sy=2)
sel4 = om.MSelectionList(); sel4.add("pl"); pd = om.MDagPath(); sel4.getDagPath(0, pd); pd.extendToShape()
fv = om.MItMeshFaceVertex(pd)
print(fv.count(), fv.index(), fv.vertexId(), fv.vertId(), fv.faceId(), fv.faceVertexId(), fv.faceVertId())
print(fv.faceVertex().apiType() == om.MFn.kMeshVtxFaceComponent, fv.currentItem().apiType() == om.MFn.kMeshVtxFaceComponent)
n = om.MVector(); print(fv.getNormal(n) is None, round(n.length(), 4), fv.normalId() >= 0, fv.tangentId() >= 0)
print(round(fv.getTangent().length(), 4), round(fv.getBinormal().length(), 4))
print(fv.hasUVs(), fv.getUVIndex() >= 0, fv.hasColor(), fv.getColorIndex())
c = om.MColor(); print(fv.getColor(c) is None)
cmds.polyColorSet("pl", create=True, colorSet="paint")
cmds.polyColorPerVertex("pl.vtx[*]", rgb=(1, 0, 0))
fv2 = om.MItMeshFaceVertex(pd)
print(fv2.hasColor(), round(fv2.getColor().r, 4), fv2.getColorIndex())
pcf = om.MFnSingleIndexedComponent(); pc = pcf.create(om.MFn.kMeshPolygonComponent); pcf.addElement(0)
fvp = om.MItMeshFaceVertex(pd, pc)
print(fvp.count())
fv3 = om.MItMeshFaceVertex(pd)
pf = om.MScriptUtil(); pf.createFromInt(-1); fp = pf.asIntPtr()
pv = om.MScriptUtil(); pv.createFromInt(-1); vp = pv.asIntPtr()
print(fv3.setIndex(1, 2, fp, vp) is None, om.MScriptUtil.getInt(fp), om.MScriptUtil.getInt(vp), fv3.faceId(), fv3.faceVertexId())
print(fv3.updateSurface() is None, fv3.geomChanged() is None)
"#,
        &[
            "1 1 False True",
            "0 persp |persp 1 False",
            "True persp",
            "True",
            "True 1 persp",
            "boxShape boxShape True",
            "True",
            "['box', 'boxShape']",
            "True",
            "True True",
            "True True True",
            "False 0 True",
            "True True True",
            "True True True",
            "True True True True",
            "True True True",
            "True True",
            "True True True",
            "True True True True",
            "True True",
            "box",
            "True box.translateX box.translateX",
            "['box.translateX']",
            "True box.translateX",
            "False",
            "0 False ['box'] True",
            "0 True ['box.vtx[0:1]'] False",
            "3 False ['box.translateX'] True",
            "True True True",
            "True True True",
            "True",
            "True box.translateX",
            "True ['box.translateX']",
            "True True True",
            "True True []",
            "MItEdits MItInstancer MItSelectionList",
            "True True True True True",
            "True False False 0 0 0",
            "1.0 1.0",
            "8 8 0 0 False",
            "True True",
            "-0.5 -0.5",
            "True 1.0 2.0",
            "True True",
            "True True",
            "True",
            "True True False",
            "16 0 0 0 0 0 0",
            "True True",
            "True 1.0 True True",
            "1.0 1.0",
            "True True False -1",
            "True",
            "True 1.0 0",
            "4",
            "True 0 0 1 2",
            "True True",
        ],
    );
}
