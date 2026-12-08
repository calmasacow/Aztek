//! maya.OpenMaya.MTransformationMatrix: adding rotations and shear, and setting the rotation from an axis.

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

fn rotations() {
    expect(
        r#"
import math
import maya.OpenMaya as om
T = om.MTransformationMatrix
def e(m):
    r = m.eulerRotation()
    return (abs(round(r.x, 5)), abs(round(r.y, 5)), abs(round(r.z, 5)))
t = T()
print(t.addRotation([0.1, 0.2, 0.3], T.kXYZ, om.MSpace.kObject) is t)
print(e(t), t.rotationOrder())
t = T()
t.addRotation([0.0, 0.0, 0.5], T.kXYZ, om.MSpace.kPreTransform)
print(e(t))
t = T()
t.addRotation([0.1, 0.2, 0.3], T.kZYX, om.MSpace.kObject)
print(e(t), t.rotationOrder())
t = T()
print(t.addRotationQuaternion(0.0, 1.0, 0.0, 1.0, om.MSpace.kObject) is t)
print(round(t.eulerRotation().y, 5))
t = T()
t.addRotationQuaternion(0.0, 2.0, 0.0, 2.0, om.MSpace.kObject)
print(round(t.eulerRotation().y, 5))
t = T()
t.addRotationQuaternion(0.0, 0.0, 0.0, 1.0, om.MSpace.kObject)
print(e(t))
t = T()
print(t.setToRotationAxis(om.MVector(0.0, 0.0, 2.0), 1.0) is t)
print(abs(round(t.eulerRotation().z, 5)), abs(round(t.eulerRotation().x, 5)))
t = T()
t.setToRotationAxis(om.MVector(0.0, 0.0, 0.0), 1.0)
print(e(t))
t = T()
t.addRotation([0.0, 0.4, 0.0], T.kXYZ, om.MSpace.kObject)
t.setToRotationAxis(om.MVector(1.0, 0.0, 0.0), math.pi / 2.0)
print(round(t.eulerRotation().x, 5))
"#,
        &[
            "True",
            "(0.1, 0.2, 0.3) 1",
            "(0.0, 0.0, 0.5)",
            "(0.15642, 0.16003, 0.32261) 1",
            "True",
            "1.5708",
            "1.5708",
            "(0.0, 0.0, 0.0)",
            "True",
            "1.0 0.0",
            "(0.0, 0.0, 0.0)",
            "1.5708",
        ],
    );
}

fn shear() {
    expect(
        r#"
import maya.OpenMaya as om
T = om.MTransformationMatrix
t = T()
print(t.addShear([0.5, 0.25, 0.1], om.MSpace.kObject) is t)
print([round(x, 5) for x in t.shear()])
t.setShear([0.5, 0.25, 0.1])
t.addShear([0.1, 0.2, 0.3], om.MSpace.kObject)
print([round(x, 5) for x in t.shear()])
t.addShear([0.0, 0.0, 0.0], om.MSpace.kObject)
print([round(x, 5) for x in t.shear()])
u = om.MScriptUtil(); u.createFromList([2.0, 1.0, 4.0], 3)
t2 = T(); t2.setShear([0.5, 0.25, 0.1])
print(t2.addShear(u.asDoublePtr(), om.MSpace.kObject) is t2, [round(x, 5) for x in t2.shear()])
v = om.MScriptUtil(); v.createFromList([0.5, 0.0, 0.0], 3)
t3 = T(); t3.setShear([0.5, 0.25, 0.1])
print(t3.addShear(v.asDoublePtr(), om.MSpace.kObject) is t3, [round(x, 5) for x in t3.shear()])
"#,
        &[
            "True",
            "[0.0, 0.0, 0.0]",
            "[0.05, 0.05, 0.03]",
            "[0.0, 0.0, 0.0]",
            "True [1.0, 0.25, 0.4]",
            "True [0.25, 0.0, 0.0]",
        ],
    );
}

#[test]
fn python_api_mtransformationmatrix() {
    aztek_init();
    rotations();
    shear();
}
