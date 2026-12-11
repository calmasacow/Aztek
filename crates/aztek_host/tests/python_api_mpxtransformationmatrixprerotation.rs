//! The Python API 1.0 MPxTransformationMatrixPreRotation: the matrix's pre-rotation quaternion and construction forms.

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
fn python_api_mpxtransformationmatrixprerotation() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx

q = om.MQuaternion(0.0, 0.0, 0.0, 1.0)
t = om.MTransformationMatrix()
t.setRotation(q)
m = ompx.MPxTransformationMatrixPreRotation(t)
print(m.preRotation() == q)
print(issubclass(ompx.MPxTransformationMatrixPreRotation, ompx.MPxTransformationMatrix))
d = ompx.MPxTransformationMatrixPreRotation()
print(d.preRotation() == om.MQuaternion())
c = ompx.MPxTransformationMatrixPreRotation(m)
print(c.preRotation() == q)
n = ompx.MPxTransformationMatrixPreRotation(om.MMatrix())
print(round(n.preRotation().w) == 1)
names = ["preRotation"]
print(all(callable(getattr(ompx.MPxTransformationMatrixPreRotation, n)) for n in names))
print("COUNT", len([n for n in dir(ompx.MPxTransformationMatrixPreRotation) if not n.startswith("_")]))
"#,
        &[
            "True",
            "True",
            "True",
            "True",
            "True",
            "True",
            "COUNT 80",
        ],
    );
}
