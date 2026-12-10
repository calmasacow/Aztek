//! The Python API 1.0 MPxComponentShape: the control points, transforming them with or without a component list and a
//! point cache, and the full vertex group that names them all.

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
fn python_api_mpxcomponentshape() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

c = mpx.MPxComponentShape()
cps = om.MVectorArray()
cps.append(om.MVector(1, 0, 0))
cps.append(om.MVector(0, 1, 0))
cps.append(om.MVector(0, 0, 1))
print(c.setControlPoints(cps) is None, len(c.getControlPoints()), tuple(c.getControlPoints()[0]))
print(c.type() == mpx.MPxNode.kSurfaceShape)

c.transformUsing(om.MMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 1,2,3,1]), om.MObjectArray())
print([tuple(c.getControlPoints()[i]) for i in range(3)])

one = om.MFnSingleIndexedComponent()
comp = one.create(om.MFn.kMeshVertComponent)
one.addElement(1)
compList = om.MObjectArray()
compList.append(comp)
cache = om.MPointArray()
c.transformUsing(om.MMatrix([2,0,0,0, 0,2,0,0, 0,0,2,0, 0,0,0,1]), compList, mpx.MPxComponentShape.kSavePoints, cache)
print(len(cache), tuple(cache[0]), [tuple(c.getControlPoints()[i]) for i in range(3)])
c.transformUsing(om.MMatrix([0.5,0,0,0, 0,0.5,0,0, 0,0,0.5,0, 0,0,0,1]), compList, mpx.MPxComponentShape.kRestorePoints, cache)
print([tuple(c.getControlPoints()[i]) for i in range(3)])

g = c.createFullVertexGroup()
print(om.MFnSingleIndexedComponent(g).getElements().length())
print(c.match(om.MSelectionMask(), om.MObjectArray()), c.componentToPlugs(om.MObject(), om.MSelectionList()) is None)
print(c.localShapeInAttr().isNull())
names = ["transformUsing", "componentToPlugs", "match", "createFullVertexGroup", "localShapeInAttr", "getControlPoints", "setControlPoints"]
print(all(callable(getattr(mpx.MPxComponentShape, n)) for n in names))
print("COUNT", len([n for n in dir(mpx.MPxComponentShape) if not n.startswith("_")]))
"#,
        &[
            "True 3 (1.0, 0.0, 0.0)",
            "True",
            "[(2.0, 2.0, 3.0), (1.0, 3.0, 3.0), (1.0, 2.0, 4.0)]",
            "1 (1.0, 3.0, 3.0, 1.0) [(2.0, 2.0, 3.0), (2.0, 6.0, 6.0), (1.0, 2.0, 4.0)]",
            "[(2.0, 2.0, 3.0), (1.0, 3.0, 3.0), (1.0, 2.0, 4.0)]",
            "3",
            "False True",
            "False",
            "True",
            "COUNT 140",
        ],
    );
}
