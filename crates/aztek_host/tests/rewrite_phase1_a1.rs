//! Phase 1, agent A1: the MVector axes/parallel/rotate-to surface and the protected limit, lock,
//! check-and-set and dirty calls of the 1.0 MPxTransform.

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

fn vector() {
    expect(
        r#"
import maya.OpenMaya as om

V = om.MVector
print(V.kXaxis, V.kYaxis, V.kZaxis, V.kWaxis)
print(V(1, 0, 0).isParallel(V(2, 0, 0)), V(1, 0, 0).isParallel(V(-3, 0, 0)), V(1, 0, 0).isParallel(V(0, 1, 0)))
print(V(1, 0, 0).isParallel(V(1, 1e-4, 0), 1e-10), V(1, 0, 0).isParallel(V(1, 1e-4, 0), 1e-8))
q = V(0, 1, 0).rotateTo(V(0, 0, 1))
print(type(q).__name__, round(q.w, 4), round(abs(q.x) + abs(q.y) + abs(q.z), 4))
print((V(0, 1, 0) * q.asMatrix()).isEquivalent(V(0, 0, 1), 1e-9))
q = V(1, 0, 0).rotateTo(V(-1, 0, 0))
print(type(q).__name__, round(q.w, 4), (V(1, 0, 0) * q.asMatrix()).isEquivalent(V(-1, 0, 0), 1e-9))
q = V(1, 2, 3).rotateTo(V(1, 2, 3))
print(round(abs(q.x) + abs(q.y) + abs(q.z), 4), round(q.w, 4))
"#,
        &[
            "0 1 2 3",
            "True True False",
            "False True",
            "MQuaternion 0.7071 0.7071",
            "True",
            "MQuaternion 0.0 True",
            "0.0 1.0",
        ],
    );
}

fn transform_limits_and_locks() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

print(mpx.MPxTransform is om.MPxTransform)
names = (
    "applyTranslationLimits", "applyTranslationLocks", "applyRotationLimits", "applyRotationLocks",
    "applyScaleLimits", "applyScaleLocks", "applyShearLocks", "applyRotateOrientationLocks",
    "applyScaleLocksPivot", "applyRotatePivotLocks", "applyScaleLocksPivotTranslate",
    "applyRotatePivotLocksTranslate", "dirtyMatrix", "dirtyTranslation", "dirtyRotation", "dirtyScale",
    "dirtyShear", "dirtyRotateOrientation", "dirtyScalePivot", "dirtyRotatePivot",
    "dirtyScalePivotTranslation", "dirtyRotatePivotTranslation", "checkAndSetTranslation",
    "checkAndSetRotation", "checkAndSetScale", "checkAndSetShear", "checkAndSetRotateOrientation",
    "checkAndSetRotatePivot", "checkAndSetRotatePivotTranslation", "checkAndSetScalePivot",
    "checkAndSetScalePivotTranslation", "clearLimits", "className",
)
print(all(callable(getattr(mpx.MPxTransform, n)) for n in names), len(names))
print(mpx.MPxTransform.className())

t = mpx.MPxTransform()
T = om.MFnTransform
t.enableLimit(T.kTranslateMinX, True)
t.setLimit(T.kTranslateMinX, -2.0)
t.enableLimit(T.kTranslateMaxX, True)
t.setLimit(T.kTranslateMaxX, 3.0)
v = t.applyTranslationLimits(om.MVector(-5.0, 4.0, 0.0), None)
print(round(v.x, 3), v.y)
print(round(t.applyTranslationLimits(om.MVector(9.0, 0.0, 0.0), None).x, 3))
print(round(t.applyTranslationLimits(om.MVector(1.0, 0.0, 0.0), None).x, 3))
st = om.MStatus()
print(st.statusCode(), t.applyTranslationLimits(om.MVector(0.0, 0.0, 0.0), None, st) is not None, st.statusCode())

t.enableLimit(T.kScaleMinX, True)
t.setLimit(T.kScaleMinX, 0.5)
t.enableLimit(T.kScaleMaxX, True)
t.setLimit(T.kScaleMaxX, 2.0)
s = t.applyScaleLimits(om.MVector(0.1, 5.0, 0.001), None)
print(round(s.x, 3), round(s.y, 3), round(s.z, 3))

t.enableLimit(T.kRotateMinY, True)
t.setLimit(T.kRotateMinY, -0.5)
t.enableLimit(T.kRotateMaxY, True)
t.setLimit(T.kRotateMaxY, 0.5)
r = t.applyRotationLimits(om.MEulerRotation(0.1, 2.0, -0.2, om.MEulerRotation.kZYX), None)
print(round(r.x, 3), round(r.y, 3), round(r.z, 3), r.order)

print(t.applyTranslationLocks(om.MVector(1, 2, 3), om.MVector(9, 9, 9)) == om.MVector(1, 2, 3))
print(t.applyRotationLocks(om.MEulerRotation(0.1, 0.2, 0.3), om.MEulerRotation(1, 2, 3)).isEquivalent(om.MEulerRotation(0.1, 0.2, 0.3), 1e-9))
print(t.applyScaleLocks(om.MVector(2, 3, 4), om.MVector(0, 0, 0)) == om.MVector(2, 3, 4))
print(t.applyShearLocks(om.MVector(0.1, 0.2, 0.3), om.MVector(0, 0, 0)) == om.MVector(0.1, 0.2, 0.3))
print(t.applyRotateOrientationLocks(om.MEulerRotation(0.1, 0.2, 0.3), om.MEulerRotation(0, 0, 0)).isEquivalent(om.MEulerRotation(0.1, 0.2, 0.3), 1e-9))
p = t.applyScaleLocksPivot(om.MPoint(1, 2, 3), om.MPoint(9, 9, 9))
print(type(p).__name__, p.x, p.y, p.z)
p = t.applyRotatePivotLocks(om.MPoint(4, 5, 6), om.MPoint(0, 0, 0))
print(type(p).__name__, p.x, p.y, p.z)
print(t.applyScaleLocksPivotTranslate(om.MVector(1, 2, 3), om.MVector(0, 0, 0)) == om.MVector(1, 2, 3))
print(t.applyRotatePivotLocksTranslate(om.MVector(4, 5, 6), om.MVector(0, 0, 0)) == om.MVector(4, 5, 6))
"#,
        &[
            "True",
            "True 33",
            "MPxTransform",
            "-2.0 4.0",
            "3.0",
            "1.0",
            "0 True 0",
            "0.5 5.0 0.001",
            "0.1 0.5 -0.2 5",
            "True",
            "True",
            "True",
            "True",
            "True",
            "MVector 1.0 2.0 3.0",
            "MVector 4.0 5.0 6.0",
            "True",
            "True",
        ],
    );
}

fn transform_check_and_set() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

cmds.newScene()
t = mpx.MPxTransform()
T = om.MFnTransform
t.enableLimit(T.kTranslateMinX, True)
t.setLimit(T.kTranslateMinX, -2.0)
t.enableLimit(T.kTranslateMaxX, True)
t.setLimit(T.kTranslateMaxX, 3.0)
t.enableLimit(T.kScaleMinX, True)
t.setLimit(T.kScaleMinX, 0.5)
t.enableLimit(T.kScaleMaxX, True)
t.setLimit(T.kScaleMaxX, 2.0)
t.enableLimit(T.kRotateMinY, True)
t.setLimit(T.kRotateMinY, -0.5)
t.enableLimit(T.kRotateMaxY, True)
t.setLimit(T.kRotateMaxY, 0.5)

block = om.MDataBlock({"translate": [1.0, 2.0, 3.0], "rotate": [0.0, 0.0, 0.0], "scale": [1.0, 1.0, 1.0],
                       "shear": [0.0, 0.0, 0.0], "rotateAxis": [0.0, 0.0, 0.0], "rotatePivot": [0.0, 0.0, 0.0],
                       "scalePivot": [0.0, 0.0, 0.0], "rotatePivotTranslate": [0.0, 0.0, 0.0],
                       "scalePivotTranslate": [0.0, 0.0, 0.0]})
print(t.checkAndSetTranslation(block, None, om.MVector(9.0, 4.0, 0.0)) is None)
print(block.inputValue("translate").asDouble3())
print(t.checkAndSetScale(block, None, om.MVector(0.1, 5.0, 0.001)) is None)
print(block.inputValue("scale").asDouble3())
print(t.checkAndSetRotation(block, None, om.MEulerRotation(0.1, 2.0, -0.2)) is None)
print(block.inputValue("rotate").asDouble3())
print(t.checkAndSetShear(block, None, om.MVector(0.1, 0.2, 0.3)) is None)
print(block.inputValue("shear").asDouble3())
print(t.checkAndSetRotatePivotTranslation(block, None, om.MVector(1.5, 0.0, 0.0)) is None)
print(block.inputValue("rotatePivotTranslate").asDouble3())
print(t.checkAndSetScalePivotTranslation(block, None, om.MVector(0.0, 2.5, 0.0)) is None)
print(block.inputValue("scalePivotTranslate").asDouble3())

# A locked channel holds the value the block already has.
cmds.createNode("transform", n="a1LockedTransform")
sel = om.MSelectionList()
sel.add("a1LockedTransform")
obj = om.MObject()
sel.getDependNode(0, obj)
plug = om.MFnDependencyNode(obj).findPlug("tx", False)
plug.setLocked(True)
locked = om.MDataBlock({"translate": [1.0, 2.0, 3.0]})
print(t.checkAndSetTranslation(locked, plug, om.MVector(9.0, 4.0, 0.0)) is None)
print(locked.inputValue("translate").asDouble3())

# A rotate orientation change keeps the transform by adjusting the rotation.
block = om.MDataBlock({"rotateAxis": [0.0, 0.0, 0.0], "rotate": [0.0, 0.0, 0.0]})
print(t.checkAndSetRotateOrientation(block, None, om.MEulerRotation(0.1, 0.2, 0.3)) is None)
a = block.inputValue("rotateAxis").asDouble3()
r = block.inputValue("rotate").asDouble3()
print(round(a[0], 3), round(a[1], 3), round(a[2], 3))
print(om.MQuaternion(om.MEulerRotation(a[0], a[1], a[2]).asQuaternion() * om.MEulerRotation(r[0], r[1], r[2]).asQuaternion()).isEquivalent(om.MQuaternion(), 1e-9))

# A balanced rotate pivot keeps the object where it was by moving the pivot translation. On an
# unrotated transform the two pivots cancel, so a quarter turn is used to make the difference show.
import math
t3 = mpx.MPxTransform()
t3.rotateTo(om.MEulerRotation(0.0, 0.0, math.pi / 2.0))
block = om.MDataBlock({"rotatePivot": [0.0, 0.0, 0.0], "rotatePivotTranslate": [0.0, 0.0, 0.0]})
print(t3.checkAndSetRotatePivot(block, None, om.MPoint(1.0, 2.0, 3.0)) is None)
print(block.inputValue("rotatePivot").asDouble3())
print(tuple(round(x, 3) for x in block.inputValue("rotatePivotTranslate").asDouble3()))

# A balanced scale pivot on a scaled transform does the same.
t2 = mpx.MPxTransform()
t2.scaleTo(om.MVector(2.0, 2.0, 2.0))
block = om.MDataBlock({"scalePivot": [0.0, 0.0, 0.0], "scalePivotTranslate": [0.0, 0.0, 0.0]})
print(t2.checkAndSetScalePivot(block, None, om.MPoint(1.0, 2.0, 3.0)) is None)
print(block.inputValue("scalePivot").asDouble3())
print(block.inputValue("scalePivotTranslate").asDouble3())
"#,
        &[
            "True",
            "(3.0, 4.0, 0.0)",
            "True",
            "(0.5, 5.0, 0.001)",
            "True",
            "(0.1, 0.5, -0.2)",
            "True",
            "(0.1, 0.2, 0.3)",
            "True",
            "(1.5, 0.0, 0.0)",
            "True",
            "(0.0, 2.5, 0.0)",
            "True",
            "(1.0, 2.0, 3.0)",
            "True",
            "0.1 0.2 0.3",
            "True",
            "True",
            "(1.0, 2.0, 3.0)",
            "(-3.0, -1.0, 0.0)",
            "True",
            "(1.0, 2.0, 3.0)",
            "(1.0, 2.0, 3.0)",
        ],
    );
}

fn transform_dirty() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

t = mpx.MPxTransform()
t.translateTo(om.MVector(1.0, 2.0, 3.0))
print(t.dirtyTranslation(om.MVector(1.0, 2.0, 3.0)) is None, "translation" in t._dirty_sections)
print(t.dirtyTranslation(om.MVector(0.0, 0.0, 0.0)) is None, "translation" in t._dirty_sections)

t = mpx.MPxTransform()
t.rotateTo(om.MEulerRotation(0.1, 0.2, 0.3))
print(t.dirtyRotation(om.MEulerRotation(0.1, 0.2, 0.3)) is None, "rotation" in t._dirty_sections)
print(t.dirtyRotation(om.MEulerRotation(0.4, 0.5, 0.6)) is None, "rotation" in t._dirty_sections)

t = mpx.MPxTransform()
t.scaleTo(om.MVector(2.0, 3.0, 4.0))
print(t.dirtyScale(om.MVector(2.0, 3.0, 4.0)) is None, "scale" in t._dirty_sections)
print(t.dirtyScale(om.MVector(1.0, 1.0, 1.0)) is None, "scale" in t._dirty_sections)

t = mpx.MPxTransform()
t.shearTo(om.MVector(0.1, 0.2, 0.3))
print(t.dirtyShear(om.MVector(0.1, 0.2, 0.3)) is None, "shear" in t._dirty_sections)
print(t.dirtyShear(om.MVector(0.0, 0.0, 0.0)) is None, "shear" in t._dirty_sections)

t = mpx.MPxTransform()
orient = om.MEulerRotation(0.1, 0.2, 0.3)
t.setRotateOrientation(orient.asQuaternion())
print(t.dirtyRotateOrientation(orient) is None, "rotateOrientation" in t._dirty_sections)
print(t.dirtyRotateOrientation(om.MEulerRotation(0.4, 0.5, 0.6)) is None, "rotateOrientation" in t._dirty_sections)

t = mpx.MPxTransform()
t.setRotatePivot(om.MPoint(1.0, 2.0, 3.0), om.MSpace.kTransform, False)
print(t.dirtyRotatePivot(om.MPoint(1.0, 2.0, 3.0)) is None, "rotatePivot" in t._dirty_sections)
print(t.dirtyRotatePivot(om.MPoint(9.0, 9.0, 9.0)) is None, "rotatePivot" in t._dirty_sections)

t = mpx.MPxTransform()
t.setScalePivot(om.MPoint(4.0, 5.0, 6.0), om.MSpace.kTransform, False)
print(t.dirtyScalePivot(om.MPoint(4.0, 5.0, 6.0)) is None, "scalePivot" in t._dirty_sections)
print(t.dirtyScalePivot(om.MPoint(9.0, 9.0, 9.0)) is None, "scalePivot" in t._dirty_sections)

t = mpx.MPxTransform()
t.setRotatePivotTranslation(om.MVector(0.5, 0.0, 0.0))
print(t.dirtyRotatePivotTranslation(om.MVector(0.5, 0.0, 0.0)) is None, "rotatePivotTranslation" in t._dirty_sections)
print(t.dirtyRotatePivotTranslation(om.MVector(9.0, 9.0, 9.0)) is None, "rotatePivotTranslation" in t._dirty_sections)

t = mpx.MPxTransform()
t.setScalePivotTranslation(om.MVector(0.0, 0.5, 0.0))
print(t.dirtyScalePivotTranslation(om.MVector(0.0, 0.5, 0.0)) is None, "scalePivotTranslation" in t._dirty_sections)
print(t.dirtyScalePivotTranslation(om.MVector(9.0, 9.0, 9.0)) is None, "scalePivotTranslation" in t._dirty_sections)

print(t.dirtyMatrix() is None, t._matrix_dirty, "matrix" in t._dirty_sections)
"#,
        &[
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True False",
            "True True",
            "True True True",
        ],
    );
}

#[test]
fn rewrite_phase1_a1() {
    aztek_init();
    vector();
    transform_limits_and_locks();
    transform_check_and_set();
    transform_dirty();
}
