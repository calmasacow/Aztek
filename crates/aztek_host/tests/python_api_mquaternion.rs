//! maya.OpenMaya.MQuaternion: scaling all four parts in place.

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

fn scaling() {
    expect(
        r#"
import maya.OpenMaya as om
q = om.MQuaternion(1.0, 2.0, 3.0, 4.0)
r = q.scaleIt(2.0)
print(r is q, q.x, q.y, q.z, q.w)
print(q.scaleIt(0.5) is q, q.x, q.y, q.z, q.w)
print(q.scaleIt(-1.0) is q, q.x, q.y, q.z, q.w)
print(q.scaleIt(0.0) is q, q.x, q.y, q.z, q.w)
q = om.MQuaternion(1.0, 2.0, 3.0, 4.0)
n = q.scaleIt(2.0).normal()
print(round(n.x, 5), round(n.y, 5), round(n.z, 5), round(n.w, 5), round(n.x * n.x + n.y * n.y + n.z * n.z + n.w * n.w, 5))
print(om.MQuaternion.kTolerance)
import maya.api.OpenMaya as om2
q2 = om2.MQuaternion(1.0, 1.0, 1.0, 1.0)
print(q2.scaleIt(3.0) is q2, q2.x, q2.w)
"#,
        &[
            "True 2.0 4.0 6.0 8.0",
            "True 1.0 2.0 3.0 4.0",
            "True -1.0 -2.0 -3.0 -4.0",
            "True -0.0 -0.0 -0.0 -0.0",
            "0.18257 0.36515 0.54772 0.7303 1.0",
            "1e-10",
            "True 3.0 3.0",
        ],
    );
}

#[test]
fn python_api_mquaternion() {
    aztek_init();
    scaling();
}
