//! Python API 1.0 rewrite, Agent 3: the remaining data-handle, graph, array and surface members of the from-scratch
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
fn rewrite_iter_misc() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
block = om.MDataBlock({"n": 1.5})
copy = om.MDataBlock(block)
print(copy.inputValue("n").asDouble())
h = block.inputValue("n")
a = om.MScriptUtil(); a.createFromInt(0); ap = a.asBoolPtr()
b = om.MScriptUtil(); b.createFromInt(0); bp = b.asBoolPtr()
print(h.isGeneric(ap, bp), om.MScriptUtil.getBool(ap), om.MScriptUtil.getBool(bp))
print(h.geometryTransformMatrix()[0][0], h.data().isNull(), h.asMObject().isNull())
print(h.asMeshTransformed().isNull(), h.asNurbsSurfaceTransformed().isNull(), h.asSubdSurfaceTransformed().isNull(), h.asNurbsCurveTransformed().isNull())
print(h.asChar(), h.asUChar(), h.asShort(), h.asLong(), h.asInt64())
print(h.setMObject(om.MObject()) is None)
print(h.setClean() is None)
block2 = om.MDataBlock({"arr": [[0, 1.0], [2, 3.0]]}, {}, {}, om.MTime())
arr = block2.inputArrayValue("arr")
print(arr.outputValue().asDouble(), arr.outputArrayValue().elementCount())
arr.jumpToPhysicalElement(1); print(arr.elementIndex())
arr.jumpToLogicalElement(0); print(arr.elementIndex())
bd = om.MArrayDataBuilder(block2, "arr", 2)
bd.addLastArray(); print(bd.elementCount())
bd.addElementArray(9); print(bd.elementCount())
print(om.MIteratorType.className())
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); box = om.MObject(); sel.getDependNode(0, box)
g = om.MItDependencyGraph(box)
print(g.currentItem().hasFn(om.MFn.kTransform), g.thisPlug().isNull(), g.thisNodeHasUnknownType(), g.previousPlug().isNull())
print(g.currentDirection() == om.MItDependencyGraph.kDownstream, g.currentTraversal() == om.MItDependencyGraph.kDepthFirst, g.currentLevel() == om.MItDependencyGraph.kNodeLevel)
print(g.rootPlug().isNull(), g.thisNode().hasFn(om.MFn.kTransform))
cmds.nurbsPlane(n="pl3", u=2, v=2, ch=False)
sel2 = om.MSelectionList(); sel2.add("pl3"); dp = om.MDagPath(); sel2.getDagPath(0, dp); dp.extendToShape()
sc = om.MFnSingleIndexedComponent(); comp = sc.create(om.MFn.kSurfaceCVComponent); sc.addElements([0, 1])
it = om.MItSurfaceCV(dp, comp)
ids = []
while not it.isDone():
    while not it.isRowDone():
        ids.append(it.index()); it.next()
    it.nextRow()
print(ids)
print(om.MItSurfaceCV.className(), om.MItCurveCV.className())
"#,
        &[
            "1.5",
            "False False False",
            "1.0 True True",
            "True True True True",
            "1 1 1 1 1",
            "True",
            "True",
            "1.0 0",
            "2",
            "0",
            "3",
            "4",
            "MIteratorType",
            "True True False True",
            "True True True",
            "True True",
            "[0, 1]",
            "MItSurfaceCV MItCurveCV",
        ],
    );
}
