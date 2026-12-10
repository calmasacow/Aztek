//! The Python API 1.0 MPxTransformPreRotation: its transformation matrix and the pre-rotation it reports.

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
fn python_api_mpxtransformprerotation() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx

t = ompx.MPxTransformPreRotation()
print(issubclass(ompx.MPxTransformPreRotation, ompx.MPxTransform))
print(t.type() == ompx.MPxNode.kTransformNode)
q = t.getPreRotation()
print(isinstance(q, om.MQuaternion), round(q.w) == 1)
m = t.createTransformationMatrix()
print(isinstance(m, ompx.MPxTransformationMatrixPreRotation))
print(m.preRotation() == q)
c = ompx.MPxTransformPreRotation(t)
print(c.getPreRotation() == q)
names = ["getPreRotation", "createTransformationMatrix", "type"]
print(all(callable(getattr(ompx.MPxTransformPreRotation, n)) for n in names))
print("COUNT", len([n for n in dir(ompx.MPxTransformPreRotation) if not n.startswith("_")]))
"#,
        &[
            "True",
            "True",
            "True True",
            "True",
            "True",
            "True",
            "True",
            "COUNT 230",
        ],
    );
}
