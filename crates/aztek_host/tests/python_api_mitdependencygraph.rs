//! The Python API 1.0 MItDependencyGraph: node and plug traversal, its settings and toggles, the paths it keeps,
//! pruning, and the relationship and world-space flags.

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
fn python_api_mitdependencygraph() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box", ch=True)
drv = cmds.spaceLocator(n="drv")[0]
cmds.connectAttr("drv.tx", "box.tx")
sel = om.MSelectionList(); sel.add("box"); box = om.MObject(); sel.getDependNode(0, box)
selh = om.MSelectionList(); selh.add("polyCube1"); hist = om.MObject(); selh.getDependNode(0, hist)
seld = om.MSelectionList(); seld.add("drv"); drvo = om.MObject(); seld.getDependNode(0, drvo)
print(om.MItDependencyGraph.kDownstream, om.MItDependencyGraph.kUpstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kBreadthFirst)
print(om.MItDependencyGraph.kNodeLevel, om.MItDependencyGraph.kPlugLevel, om.MItDependencyGraph.kDependsOn, om.MItDependencyGraph.kConnectedTo, om.MItDependencyGraph.kEvaluationGraph)
it = om.MItDependencyGraph(hist, om.MFn.kInvalid, om.MItDependencyGraph.kDownstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kNodeLevel)
print(om.MFnDependencyNode(it.thisNode()).name(), om.MFnDependencyNode(it.rootNode()).name(), om.MFnDependencyNode(it.currentItem()).name())
print(it.isDone(), it.thisNodeHasUnknownType(), it.nodeDepth(), it.currentPlug().isNull() or it.currentPlug().name())
print(it.isDirectionDownStream(), it.currentDirection() == om.MItDependencyGraph.kDownstream, it.isTraversalDepthFirst(), it.currentTraversal() == om.MItDependencyGraph.kDepthFirst)
print(it.atNodeLevel(), it.currentLevel() == om.MItDependencyGraph.kNodeLevel, it.currentRelationship() == om.MItDependencyGraph.kDependsOn)
print(it.currentFilter() == om.MFn.kInvalid, it.isPruningOnFilter(), it.isTraversingOverWorldSpaceDependents())
print(it.previousPlug().isNull(), len(list(it.getNodePath())), len(list(it.getPlugPath())), len(list(it.getNodesVisited())))
it.next()
print(not it.isDone(), it.previousPlug().isNull(), len(list(it.getNodePath())) >= 2)
print(om.MFnDependencyNode(it.getNodePath()[0]).name(), om.MFnDependencyNode(list(it.getNodePath())[0]).name())
print(it.setCurrentFilter(om.MFn.kMesh) is None, it.currentFilter() == om.MFn.kMesh, it.resetFilter() is None, it.currentFilter() == om.MFn.kInvalid)
print(it.enablePruningOnFilter() is None, it.isPruningOnFilter(), it.disablePruningOnFilter() is None, it.isPruningOnFilter())
print(it.setTraversalOverWorldSpaceDependents(True) is None, it.isTraversingOverWorldSpaceDependents(), it.setTraversalOverWorldSpaceDependents(False) is None)
print(it.setCurrentRelationship(om.MItDependencyGraph.kConnectedTo) is None, it.currentRelationship() == om.MItDependencyGraph.kConnectedTo)
try:
    it.setCurrentRelationship(9)
    print("no failure")
except RuntimeError:
    print("relationship refused")
print(it.currentRelationship() == om.MItDependencyGraph.kConnectedTo, it.toggleDirection() is None, it.isDirectionDownStream() == False, it.currentDirection() == om.MItDependencyGraph.kUpstream)
print(it.toggleDirection() is None, it.isDirectionDownStream())
print(it.toggleTraversal() is None, it.isTraversalDepthFirst() == False, it.currentTraversal() == om.MItDependencyGraph.kBreadthFirst)
print(it.toggleTraversal() is None, it.isTraversalDepthFirst())
print(it.toggleLevel() is None, it.atNodeLevel() == False, it.currentLevel() == om.MItDependencyGraph.kPlugLevel)
print(it.toggleLevel() is None, it.atNodeLevel(), it.currentLevel() == om.MItDependencyGraph.kNodeLevel)
nodes = om.MObjectArray(); plugs = om.MPlugArray()
print(it.getNodesVisited(nodes) is None, nodes.length() >= 1, it.getPlugsVisited(plugs) is None)
paths = om.MObjectArray(); ppaths = om.MPlugArray()
print(it.getNodePath(paths) is None, paths.length() >= 1, it.getPlugPath(ppaths) is None)
it.reset()
pr = om.MItDependencyGraph(hist, om.MFn.kInvalid, om.MItDependencyGraph.kDownstream)
pr.prune(); pr.next()
print(pr.isDone())
it.resetTo(box, om.MFn.kInvalid, om.MItDependencyGraph.kUpstream, om.MItDependencyGraph.kDepthFirst, om.MItDependencyGraph.kNodeLevel)
print(om.MFnDependencyNode(it.thisNode()).name(), it.currentRelationship() == om.MItDependencyGraph.kDependsOn)
it.reset()
while not it.isDone():
    it.next()
print(it.isDone(), om.MFnDependencyNode(it.thisNode()) if False else "done")
plug = om.MFnDependencyNode(drvo).findPlug("translateX")
itp = om.MItDependencyGraph(plug)
print(itp.currentLevel() == om.MItDependencyGraph.kPlugLevel, itp.thisPlug().name(), om.MFnDependencyNode(itp.thisNode()).name(), itp.rootPlug().name())
itp.next()
print(itp.isDone(), itp.thisPlug().name(), itp.previousPlug().name(), itp.nodeDepth())
print([p.name() for p in itp.getPlugPath()], [om.MFnDependencyNode(o).name() for o in itp.getNodePath()])
itp.resetTo(plug, om.MFn.kInvalid, om.MItDependencyGraph.kUpstream)
print(om.MFnDependencyNode(itp.thisNode()).name())
"#,
        &[
            "0 1 0 1",
            "0 1 0 1 2",
            "polyCube1 polyCube1 polyCube1",
            "False False 0 True",
            "True True True True",
            "True True True",
            "True False False",
            "True 1 0 1",
            "True True True",
            "polyCube1 polyCube1",
            "True True True True",
            "True True True False",
            "True True True",
            "True True",
            "relationship refused",
            "True True True True",
            "True True",
            "True True True",
            "True True",
            "True True True",
            "True True True",
            "True True True",
            "True True True",
            "True",
            "box True",
            "True done",
            "True drv.translateX drv drv.translateX",
            "False box.translateX drv.translateX 1",
            "['drv.translateX', 'box.translateX'] ['drv', 'box']",
            "drv",
        ],
    );
}
