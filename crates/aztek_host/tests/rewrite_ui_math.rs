//! The Python API 1.0 plane, bounding box and euler rotation: the value classes the 1.0 suite did not reach.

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

fn plane() {
    expect(
        r#"
import math
import maya.OpenMaya as om
p = om.MPlane()
print(p.normal(), p.distance(), om.MPlane.className())
p.setPlane(om.MVector(0, 1, 0), -2)
print(p.normal(), p.distance(), p.directedDistance(om.MPoint(0, 5, 0)), p.relativeDistance(om.MPoint(0, 5, 0)))
print(p.directedDistance(om.MPoint(0, -1, 0)), p.distance(om.MPoint(0, -5, 0)))
q = om.MPlane()
q.setPlane(0, 2, 0, -4)
print(q.normal(), q.distance(), q == p)
print(om.MPlane(p) == p, p != q)
"#,
        &[
            "(0, 0, 1) 0.0 MPlane",
            "(0, 1, 0) -2.0 3.0 3.0",
            "-3.0 7.0",
            "(0, 1, 0) -2.0 True",
            "True False",
        ],
    );
}

fn bounding_box() {
    expect(
        r#"
import maya.OpenMaya as om
b = om.MBoundingBox()
print(b.min(), b.max(), b.width(), b.height(), b.depth(), b.contains(om.MPoint(0, 0, 0)))
b.expand(om.MPoint(1, 2, 3))
print(b.min(), b.max(), b.center(), b.width(), b.height(), b.depth())
b.expand(om.MPoint(-1, 0, 0))
print(b.min(), b.max(), b.width())
print(b.contains(om.MPoint(0, 1, 1)), b.contains(om.MPoint(2, 0, 0)))
other = om.MBoundingBox(om.MPoint(0.5, 0.5, 0.5), om.MPoint(9, 9, 9))
print(b.intersects(other), b.intersects(om.MBoundingBox(om.MPoint(5, 5, 5), om.MPoint(6, 6, 6))), b.intersects(om.MBoundingBox(om.MPoint(1.1, 5, 5), om.MPoint(6, 6, 6)), 0.2))
c = om.MBoundingBox(om.MBoundingBox(b))
print(c == b, c.min(), c.max())
m = om.MMatrix()
m.setElement(3, 0, 10.0)
c.transformUsing(m)
print(c.min(), c.max())
b.expand(om.MBoundingBox(om.MPoint(4, 4, 4), om.MPoint(5, 5, 5)))
print(b.max())
c.clear()
print(c.min(), c.max(), c.width())
"#,
        &[
            "(0, 0, 0, 1) (0, 0, 0, 1) 0.0 0.0 0.0 False",
            "(1, 2, 3, 1) (1, 2, 3, 1) (1, 2, 3, 1) 0.0 0.0 0.0",
            "(-1, 0, 0, 1) (1, 2, 3, 1) 2.0",
            "True False",
            "True False False",
            "True (-1, 0, 0, 1) (1, 2, 3, 1)",
            "(9, 0, 0, 1) (11, 2, 3, 1)",
            "(5, 5, 5, 1)",
            "(0, 0, 0, 1) (0, 0, 0, 1) 0.0",
        ],
    );
}

fn euler_rotation() {
    expect(
        r#"
import math
import maya.OpenMaya as om
E = om.MEulerRotation
print(E.kXYZ, E.kXZY, E.kYXZ, E.kYZX, E.kZXY, E.kZYX, E.kTolerance)
e = E()
print(e.x, e.y, e.z, e.order, e.isZero(), e.asVector())
e = E(0.1, 0.2, 0.3)
print(e.x, e.y, e.z, e.order)
print([type(v).__name__ for v in (e.asMatrix(), e.asQuaternion())])
print((om.MVector(0, 1, 0) * E(math.pi / 2, 0, 0).asMatrix()).isEquivalent(om.MVector(0, 0, 1), 1e-9))
q = E(0.3, -0.5, 0.7).asQuaternion()
print(E(q).isEquivalent(E(0.3, -0.5, 0.7), 1e-9))
ok = True
for order in range(6):
    from math import pi
    src = E(0.3, -0.5, 0.7, order)
    ok = ok and E.decompose(src.asMatrix(), order).isEquivalent(src, 1e-9)
print(ok)
z = E(0.1, 0.2, 0.3).reorder(E.kZYX)
print(z.order, z.isEquivalent(E(0.1, 0.2, 0.3), 1e-9))
inv = E(0.1, 0.2, 0.3).inverse()
print((inv.asMatrix() * E(0.1, 0.2, 0.3).asMatrix()).isEquivalent(om.MMatrix.kIdentity, 1e-9))
b = E(4.0, -4.0, 7.0).bound()
print(round(b.x, 4), round(b.y, 4), round(b.z, 4), b.isEquivalent(E(4.0, -4.0, 7.0), 1e-9))
alt = E(0.1, 0.2, 0.3).alternateSolution()
print(round(alt.x, 4), round(alt.y, 4), round(alt.z, 4), alt.isEquivalent(E(0.1, 0.2, 0.3), 1e-9))
cut = E(0.1, 0.2, 0.3).closestCut(E(6.4, 0.2, 0.3))
print(round(cut.x, 4), cut.isEquivalent(E(0.1, 0.2, 0.3), 1e-9))
close = E(0.1, 0.2, 0.3).closestSolution(E(3.3, 0.2, 0.3))
print(close.isEquivalent(E(0.1, 0.2, 0.3), 1e-9))
e = E(); e.setValue(1, 2, 3, E.kZYX); print(e.x, e.y, e.z, e.order)
e.setToIdentity(); print(e.isZero())
e = E(); e.incrementalRotateBy(om.MVector(0, 0, 0.5), om.MSpace.kObject); print(round(e.z, 4), e.order)
print(type(E.kIdentity).__name__, E.kIdentity.isZero())
"#,
        &[
            "0 1 2 3 4 5 1e-10",
            "0.0 0.0 0.0 0 True (0, 0, 0)",
            "0.1 0.2 0.3 0",
            "['MMatrix', 'MQuaternion']",
            "True",
            "True",
            "True",
            "5 True",
            "True",
            "-2.2832 2.2832 0.7168 True",
            "3.2416 2.9416 3.4416 True",
            "6.3832 True",
            "True",
            "1.0 2.0 3.0 5",
            "True",
            "0.5 0",
            "MEulerRotation True",
        ],
    );
}

#[test]
fn python_api_rewrite_ui_math() {
    aztek_init();
    plane();
    bounding_box();
    euler_rotation();
}
