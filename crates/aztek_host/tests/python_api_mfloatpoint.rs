//! The Python API 1.0 MFloatPoint: setCast from a point, a vector and a four-number sequence.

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
fn python_api_mfloatpoint() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
p = om.MFloatPoint()
print(p.setCast(om.MPoint(1.5, 2.5, 3.5, 2.0)) is None, p.x, p.y, p.z, p.w)
print(p.setCast(om.MVector(4.5, 5.5, 6.5)) is None, p.x, p.y, p.z, p.w)
print(p.setCast([7.5, 8.5, 9.5, 3.0]) is None, p.x, p.y, p.z, p.w)
q = om.MFloatPoint(1, 2, 3, 4)
print(q.setCast(p) is None, q.w, isinstance(q, om.MFloatPoint))
"#,
        &[
            "True 1.5 2.5 3.5 2.0",
            "True 4.5 5.5 6.5 1.0",
            "True 7.5 8.5 9.5 3.0",
            "True 3.0 True",
        ],
    );
}
