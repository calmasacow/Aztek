//! Phase 1, Agent A2: the 1.0 matrix, point, vector and quaternion behavior completed from the C++ reference.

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
fn rewrite_phase1_a2_mmatrix() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
i = om.MMatrix()
print(i.det4x4(), i.det3x3(), i.isSingular(), i.adjoint().isEquivalent(om.MMatrix()), i.homogenize().isEquivalent(om.MMatrix()))
t = om.MMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 2,3,4,1])
print(t.det4x4(), t.det3x3(), t.isSingular())
print(t.adjoint().isEquivalent(om.MMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, -2,-3,-4,1])))
print(t.inverse().isEquivalent(t.adjoint()))
a = om.MMatrix([1,2,3,0, 4,5,6,0, 7,8,10,0, 0,0,0,1])
print(a.det3x3(), a.det4x4())
s = om.MMatrix([1,2,3,4, 1,2,3,4, 0,0,1,0, 0,0,0,1])
print(s.det4x4(), s.det3x3(), s.isSingular())
h = om.MMatrix([1,0,0,0, 0,2,0,0, 0,0,3,0, 2,4,6,2])
r = h.homogenize()
print(r(0,0), r(1,1), r(2,2), r(3,0), r(3,1), r(3,2), r(3,3))
p = om.MMatrix([2,0,0,0, 0,2,0,0, 0,0,2,0, 1,2,3,1])
q = om.MMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 4,5,6,1])
product = om.MMatrix()
print(product.setToProduct(p, q) is product, product.isEquivalent(p * q))
print(product.isEquivalent(om.MMatrix([2,0,0,0, 0,2,0,0, 0,0,2,0, 5,7,9,1])))
z = om.MMatrix([0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0])
print(z.homogenize().isEquivalent(z), z.adjoint().isEquivalent(z))
"#,
        &[
            "1.0 1.0 False True True",
            "1.0 1.0 False",
            "True",
            "True",
            "-3.0 -3.0",
            "0.0 0.0 True",
            "1.0 2.0 3.0 1.0 2.0 3.0 1.0",
            "True True",
            "True",
            "True True",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mfloatmatrix() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
i = om.MFloatMatrix()
print(i.det4x4(), i.det3x3(), i.isSingular(), i.adjoint().isEquivalent(om.MFloatMatrix()), i.homogenize().isEquivalent(om.MFloatMatrix()))
t = om.MFloatMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 2,3,4,1])
print(t.det4x4(), t.det3x3())
print(t.adjoint().isEquivalent(om.MFloatMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, -2,-3,-4,1])))
a = om.MFloatMatrix([1,2,3,0, 4,5,6,0, 7,8,10,0, 0,0,0,1])
print(a.det3x3(), a.det4x4())
h = om.MFloatMatrix([1,0,0,0, 0,2,0,0, 0,0,3,0, 2,4,6,2])
r = h.homogenize()
print(r(0,0), r(1,1), r(2,2), r(3,0), r(3,1), r(3,2), r(3,3))
p = om.MFloatMatrix([2,0,0,0, 0,2,0,0, 0,0,2,0, 1,2,3,1])
q = om.MFloatMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 4,5,6,1])
product = om.MFloatMatrix()
print(product.setToProduct(p, q) is product, product.isEquivalent(p * q))
print(product.isEquivalent(om.MFloatMatrix([2,0,0,0, 0,2,0,0, 0,0,2,0, 5,7,9,1])))
print(om.MFloatMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]).isEquivalent(om.MFloatMatrix([1.000001,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1])))
print(om.MFloatMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]).isEquivalent(om.MFloatMatrix([1.0001,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1])))
"#,
        &[
            "1.0 1.0 False True True",
            "1.0 1.0",
            "True",
            "-3.0 -3.0",
            "1.0 2.0 3.0 1.0 2.0 3.0 1.0",
            "True True",
            "True",
            "True",
            "False",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mpoint() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
p = om.MPoint(2, 4, 6, 2)
print(p.homogenize() is p, p.x, p.y, p.z, p.w)
print(p.rationalize() is p, p.x, p.y, p.z, p.w)
print(p.isEquivalent(om.MPoint(2, 4, 6, 2)), p.isEquivalent(om.MPoint(1, 2, 3, 1)))
print(p.isEquivalent(om.MPoint(2, 4, 6, 2.5), 1e-9))
r = om.MPoint(1, 2, 3, 2)
r.rationalize()
print(r.x, r.y, r.z, r.w)
z = om.MPoint(1, 2, 3, 0)
print(z.rationalize().x, z.w)
h = om.MPoint(1, 2, 3, 0.5)
print(h.homogenize().x, h.y, h.z, h.w)
"#,
        &[
            "True 4.0 8.0 12.0 2.0",
            "True 2.0 4.0 6.0 2.0",
            "True False",
            "False",
            "0.5 1.0 1.5 2.0",
            "1.0 0.0",
            "0.5 1.0 1.5 0.5",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mfloatpoint() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
p = om.MFloatPoint()
print(p.setCast(om.MPoint(1.5, 2.5, 3.5, 2.0)) is None, p.x, p.y, p.z, p.w)
print(p.setCast(om.MVector(4.5, 5.5, 6.5)) is None, p.x, p.y, p.z, p.w)
print(p.setCast([7.5, 8.5, 9.5, 3.0]) is None, p.x, p.y, p.z, p.w)
print(p.setCast((1, 2, 3)) is None, p.x, p.y, p.z, p.w)
q = om.MFloatPoint(2, 4, 6, 2)
print(q.homogenize() is q, q.x, q.y, q.z, q.w)
print(q.rationalize() is q, q.x, q.y, q.z, q.w)
a = om.MFloatPoint(1, 2, 3, 1)
print(a.isEquivalent(om.MFloatPoint(1.000001, 2, 3, 1)), a.isEquivalent(om.MFloatPoint(1.001, 2, 3, 1)))
print(a.isEquivalent(om.MFloatPoint(1, 2, 3, 1.000001)))
try:
    om.MFloatPoint().setCast([1, 2])
    print("no failure")
except RuntimeError:
    print("short sequence refused")
"#,
        &[
            "True 1.5 2.5 3.5 2.0",
            "True 4.5 5.5 6.5 1.0",
            "True 7.5 8.5 9.5 3.0",
            "True 1.0 2.0 3.0 1.0",
            "True 4.0 8.0 12.0 2.0",
            "True 2.0 4.0 6.0 2.0",
            "True False",
            "True",
            "short sequence refused",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mfloatvector() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
v = om.MFloatVector(1, 0, 0)
print(v.isParallel(om.MFloatVector(2, 0, 0)), v.isParallel(om.MFloatVector(-1, 0, 0)))
print(v.isParallel(om.MFloatVector(0, 1, 0)))
print(v.isParallel(om.MFloatVector(1, 1e-6, 0), 1e-5), v.isParallel(om.MFloatVector(1, 1e-4, 0), 1e-5))
print(v.isParallel(om.MFloatVector(1, 1e-6, 0)))
"#,
        &[
            "True True",
            "False",
            "True False",
            "True",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mquaternion() {
    aztek_init();
    expect(
        r#"
import math
import maya.OpenMaya as om
i = om.MQuaternion()
x = om.MVector(1, 0, 0)
r60 = om.MQuaternion(math.radians(60), x)
r120 = om.MQuaternion(math.radians(120), x)
r240 = om.MQuaternion(math.radians(240), x)
print(om.MQuaternion.dslerp(i, r120, 0.5, 1).isEquivalent(r60, 1e-9))
print(om.MQuaternion.dslerp(i, r120, 0.0, 1).isEquivalent(i, 1e-9), om.MQuaternion.dslerp(i, r120, 1.0, 1).isEquivalent(r120, 1e-9))
short = om.MQuaternion.dslerp(i, r240, 0.5, 1)
long = om.MQuaternion.dslerp(i, r240, 0.5, -1)
print(short.isEquivalent(om.MQuaternion(math.radians(-60), x), 1e-9))
print(round(long.x, 6), round(long.w, 6))
print(om.MQuaternion.dslerp(i, r240, 0.5, 0).isEquivalent(short, 1e-9))
r30 = om.MQuaternion(math.radians(30), x)
m30 = om.MQuaternion(math.radians(-30), x)
r15 = om.MQuaternion(math.radians(15), x)
print(om.MQuaternion.squadPt(i, r30, r60).isEquivalent(r30, 1e-9))
print(om.MQuaternion.squadPt(m30, i, r30).isEquivalent(i, 1e-9))
p = om.MQuaternion.squadPt(i, r30, r120)
print(p.isEquivalent(r15, 1e-9), round(p.x * p.x + p.y * p.y + p.z * p.z + p.w * p.w, 9))
print(om.MQuaternion.squadPt(i, i, i).isEquivalent(i, 1e-9))
"#,
        &[
            "True",
            "True True",
            "True",
            "0.866025 0.5",
            "True",
            "True",
            "True",
            "True 1.0",
            "True",
        ],
    );
}

#[test]
fn rewrite_phase1_a2_mpxtransformationmatrix() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaMPx as mpx
print(mpx.MPxTransformationMatrix.className())
print("className" in dir(mpx.MPxTransformationMatrix))
print(mpx.MPxTransformationMatrix().className())
"#,
        &[
            "MPxTransformationMatrix",
            "True",
            "MPxTransformationMatrix",
        ],
    );
}
