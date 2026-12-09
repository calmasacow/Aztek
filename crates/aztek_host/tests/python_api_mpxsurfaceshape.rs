//! The Python API 1.0 MPxSurfaceShape: the node kind, the renderable flag, the selection masks and the picking hooks.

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
fn python_api_mpxsurfaceshape() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

s = mpx.MPxSurfaceShape()
print(type(s).__name__, s.type() == mpx.MPxNode.kSurfaceShape)
print(s.isRenderable(), s.setRenderable(True) is None, s.isRenderable(), s.setRenderable(False) is None, s.isRenderable())
print(s.evalNodeAffectsDrawDb(None), s.convertToTweakNodePlug(om.MPlug()), s.renderGroupComponentType() == om.MFn.kInvalid)
print(s.isBounded(), s.canMakeLive(), s.excludeAsPluginShape(), s.hasActiveComponents())
print(s.newControlPointComponent().isNull(), s.localShapeInAttr().isNull(), s.createFullVertexGroup().isNull())
print(len(s.activeComponents()), s.match(om.MSelectionMask(), om.MObjectArray()))
print(s.getShapeSelectionMask().intersects(om.MSelectionMask()), s.getComponentSelectionMask().intersects(om.MSelectionMask()))
d = om.MVectorArray()
d.append(om.MVector(1, 2, 3))
print(s.vertexOffsetDirection(om.MObject(), d, mpx.MPxSurfaceShape.kNormal, True), len(d))
p = om.MPoint(4, 5, 6)
print(s.pointAtParm(om.MPoint(0, 0, 0), p), tuple(p))
q = om.MPoint(1, 1, 1)
n = om.MVector(1, 1, 1)
print(s.closestPoint(om.MPoint(), om.MVector(0, 0, 1), q, n, True), tuple(q), tuple(n))
q2 = om.MPoint(2, 2, 2)
print(s.closestPoint(om.MPoint(), q2), tuple(q2))
q3 = om.MPoint(3, 3, 3)
print(s.closestPoint(om.MPoint(), q3, 0.5), tuple(q3))
print(s.geometryIteratorSetup(om.MObjectArray(), om.MObject(), True) is None)
print(s.createFullRenderGroup().isNull(), s.undeleteComponents(om.MObjectArray(), om.MDoubleArray()))
print(s.transformUsing(om.MMatrix(), om.MObjectArray()) is None, s.tweakUsing(om.MMatrix(), om.MObjectArray(), 0, None, None) is None)
print(s.weightedTransformUsing(None, None, om.MObjectArray(), 0, None, None) is None)
names = ["closestPoint", "convertToTweakNodePlug", "evalNodeAffectsDrawDb", "geometryIteratorSetup", "getComponentSelectionMask", "getShapeSelectionMask", "isRenderable", "newControlPointComponent", "pointAtParm", "renderGroupComponentType", "setRenderable", "transformUsing", "tweakUsing", "type", "vertexOffsetDirection", "weightedTransformUsing", "weightedTweakUsing"]
print(all(callable(getattr(mpx.MPxSurfaceShape, n)) for n in names))
print("COUNT", len([n for n in dir(mpx.MPxSurfaceShape) if not n.startswith("_")]))
"#,
        &[
            "MPxSurfaceShape True",
            "False True True True False",
            "False False True",
            "False False True False",
            "True True True",
            "0 False",
            "True True",
            "False 0",
            "False (0.0, 0.0, 0.0, 1.0)",
            "False (0.0, 0.0, 0.0, 1.0) (0.0, 0.0, 0.0)",
            "False (0.0, 0.0, 0.0, 1.0)",
            "False (0.0, 0.0, 0.0, 1.0)",
            "True",
            "True False",
            "True True",
            "True",
            "True",
            "COUNT 137",
        ],
    );
}
