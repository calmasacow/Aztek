//! The Python API 1.0 MPxTransform: the transform channels, limits and static calls of a plug-in transform.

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
fn python_api_mpxtransform() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

cmds.newScene()
t = mpx.MPxTransform()
print(t.treatAsTransform(), t.isBounded(), t.getTranslation().x, t.getScale().y)
print(t.translateTo(om.MVector(1, 2, 3)) is None, t.getTranslation().x, t.getTranslation().y, t.getTranslation().z)
print(t.translateBy(om.MVector(1, 1, 1)) is None, t.getTranslation().z)
m = t.getMatrix()
print(round(m[3][0], 3), round(m[3][1], 3), round(m[3][2], 3))
mi = t.getMatrixInverse()
i = m * mi
print(round(i[3][0], 6), round(i[3][1], 6), round(i[3][2], 6))

print(t.rotateTo(om.MEulerRotation(0.0, 1.5707963267948966, 0.0)) is None)
q = t.getRotation()
e = t.getEulerRotation()
print(round(q.y, 3), round(e.y, 3), type(q).__name__, type(e).__name__)
t.rotateBy(om.MQuaternion(0.0, 0.0, 0.7071067811865476, 0.7071067811865476))
print(round(t.getRotation().w, 3))

print(t.scaleTo(om.MVector(2, 3, 4)) is None, t.getScale().x, t.getScale().z)
print(t.scaleBy(om.MVector(2, 2, 2)) is None, t.getScale().x, t.getScale().y)
print(t.shearTo(om.MVector(0.1, 0.2, 0.3)) is None)
s = t.getShear()
print(round(s.x, 3), round(s.z, 3))
print(t.shearBy(om.MVector(2, 2, 2)) is None, round(t.getShear().x, 3))

print(t.setRotatePivot(om.MPoint(1, 2, 3), om.MSpace.kTransform, True) is None)
print(t.setScalePivot(om.MPoint(4, 5, 6)) is None)
print(t.setRotatePivotTranslation(om.MVector(0.5, 0, 0)) is None)
print(t.setScalePivotTranslation(om.MVector(0, 0.5, 0)) is None)
rp = t.getRotatePivot()
sp = t.getScalePivot()
print(rp.x, rp.y, rp.z, sp.z)
print(t.getRotatePivotTranslation().x, t.getScalePivotTranslation().y)

print(t.setRotationOrder(om.MTransformationMatrix.kZYX) is None, t.getRotationOrder() == om.MTransformationMatrix.kZYX)
print(t.setRotationOrder(om.MTransformationMatrix.kXYZ, False) is None, t.getRotationOrder() == om.MTransformationMatrix.kXYZ)
print(t.setRotateOrientation(om.MQuaternion(0.0, 0.7071067811865476, 0.0, 0.7071067811865476)) is None)
print(round(t.getRotateOrientation().w, 3))

k = om.MFnTransform.kTranslateMinX
print(t.isLimited(k), t.limitValue(k))
print(t.setLimit(k, -5.0) is None, t.limitValue(k))
print(t.enableLimit(k, True) is None, t.isLimited(k))
print(t.clearLimits() is None, t.isLimited(k), t.limitValue(k))

print(t.isNonAffineMatricesEnabled(), t.setNonAffineMatricesEnabled(True) is None, t.isNonAffineMatricesEnabled())
mpx.MPxTransform.setNonAffineMatricesEnabled(False)
print(mpx.MPxTransform.isNonAffineMatricesEnabled())

n = mpx.MPxTransform()
n.translateTo(om.MVector(7, 8, 9))
t.copyInternalData(n)
print(t.getTranslation().x, t.getTranslation().z)
print(t.updateMatrixAttrs() is None)
attr = om.MFnNumericAttribute().create("probeSize", "psz", om.MFnNumericData.kDouble, 0.0)
print(mpx.MPxTransform.mustCallValidateAndSet(attr) is None)
print(t.validateAndSetValue(None, None))

cmds.createNode("transform", n="probeTransform")
sel = om.MSelectionList()
sel.add("probeTransform")
obj = om.MObject()
sel.getDependNode(0, obj)
plug = om.MFnDependencyNode(obj).findPlug("tx", False)
h = plug.asMDataHandle()
h.setDouble(3.5)
print(t.validateAndSetValue(plug, h), round(cmds.getAttr("probeTransform.tx"), 3))

print(mpx.MPxNode.kTransformNode == mpx.MPxTransform.kTransformNode, mpx.MPxTransform.kObjectSet, mpx.MPxTransform.kAssembly)
"#,
        &[
            "True False 0.0 1.0",
            "True 1.0 2.0 3.0",
            "True 4.0",
            "2.0 3.0 4.0",
            "0.0 0.0 0.0",
            "True",
            "0.707 1.571 MQuaternion MEulerRotation",
            "0.5",
            "True 2.0 4.0",
            "True 4.0 6.0",
            "True",
            "0.1 0.3",
            "True 0.2",
            "True",
            "True",
            "True",
            "True",
            "1.0 2.0 3.0 6.0",
            "0.5 0.5",
            "True True",
            "True True",
            "True",
            "0.707",
            "False -100000.0",
            "True -5.0",
            "True True",
            "True False -100000.0",
            "False True True",
            "False",
            "7.0 9.0",
            "True",
            "True",
            "1",
            "None 3.5",
            "True 12 22",
        ],
    );
}
