//! The Python API 1.0 MPxTransformationMatrix: the inverse scale and rotate matrices, interpolation, the reverse and
//! transformBy calls, reordering and the rotation-order conversions.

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

fn close(m: &str, other: &str) -> String {
    format!("print(({m}).isEquivalent({other}, 1e-9))")
}

#[test]
fn python_api_mpxtransformationmatrix() {
    aztek_init();
    let mut src = String::from(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

m = mpx.MPxTransformationMatrix()
m.setTranslation(om.MVector(1, 2, 3))
m.setScale([2.0, 3.0, 4.0])
t = m.asTransformationMatrix()
print(type(t).__name__, tuple(t.translation()), t.scale())
print(m.asScaleMatrixInverse().isEquivalent(om.MMatrix([0.5,0,0,0, 0,1.0/3.0,0,0, 0,0,0.25,0, 0,0,0,1])))
print(m.asRotateMatrixInverse().isEquivalent(om.MMatrix()))
r = m.reverse()
"""#);
    src.push_str("\n");
    src.push_str(&close("m.asMatrix() * r.asMatrix()", "om.MMatrix()"));
    src.push_str(
        r#"
m.transformBy(om.MMatrix([1,0,0,0, 0,1,0,0, 0,0,1,0, 2,0,0,1]))
print(tuple(m.translation()))
m2 = mpx.MPxTransformationMatrix()
m2.setTranslation(om.MVector(5, 2, 3))
m2.setScale([4.0, 5.0, 4.0])
i = m.asInterpolationMatrix(m2, 0.5, True)
print(i.isEquivalent(om.MMatrix([3,0,0,0, 0,4,0,0, 0,0,4,0, 4,2,3,1]), 1e-9))
i2 = m.asInterpolationMatrix(m2, 0.5, False)
print(i2.isEquivalent(om.MMatrix([3,0,0,0, 0,4,0,0, 0,0,4,0, 4,2,3,1]), 1e-9))
print(tuple(m.eulerRotateOrientation()))
m.setRotationOrder(om.MTransformationMatrix.kZYX)
print(m.rotationOrder() == om.MTransformationMatrix.kZYX)
m.setShear([0.5, 0.0, 0.0])
m.unSquishIt()
print(m.shear())
print(m.unSquishMatrix().isEquivalent(om.MMatrix()))
print(mpx.MPxTransformationMatrix.convertTransformationRotationOrder(om.MTransformationMatrix.kXYZ))
print(mpx.MPxTransformationMatrix.convertEulerRotationOrder(om.MEulerRotation.kXYZ))
print(mpx.MPxTransformationMatrix.convertRotationOrder(om.MTransformationMatrix.kZYX))
"#);
    src.push_str(
        r#"
names = ["asInterpolationMatrix", "asRotateMatrixInverse", "asScaleMatrixInverse", "asTransformationMatrix", "convertEulerRotationOrder", "convertRotationOrder", "convertTransformationRotationOrder", "eulerRotateOrientation", "reverse", "setRotationOrder", "transformBy", "unSquishIt", "unSquishMatrix"]
print(all(callable(getattr(mpx.MPxTransformationMatrix, n)) for n in names))
print("COUNT", len([n for n in dir(mpx.MPxTransformationMatrix) if not n.startswith("_")]))
"#);
    expect(
        &src,
        &[
            "MTransformationMatrix (1.0, 2.0, 3.0) [2.0, 3.0, 4.0]",
            "True",
            "True",
            "True",
            "(3.0, 2.0, 3.0)",
            "True",
            "True",
            "(0.0, 0.0, 0.0)",
            "True",
            "[0.0, 0.0, 0.0]",
            "True",
            "0",
            "1",
            "5",
            "True",
            "COUNT 78",
        ],
    );
}
