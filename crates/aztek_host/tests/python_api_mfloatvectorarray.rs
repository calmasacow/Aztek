//! The Python API 1.0 MFloatVectorArray: the begin/cbegin/end/cend iteration calls.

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
fn python_api_mfloatvectorarray() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
a = om.MFloatVectorArray()
a.append(om.MFloatVector(1, 2, 3))
a.append(om.MFloatVector(4, 5, 6))
loop = []
for v in a:
    loop.append((round(v.x, 1), type(v).__name__))
print(loop)
print([round(v.y, 1) for v in list(a)])
print([round(v.z, 1) for v in a.begin()])
print([round(v.x, 1) for v in a.cbegin()])
print(list(a.end()), list(a.cend()))
it = a.begin(); print(round(next(it).z, 1), len(list(it)))
b = om.MFloatVectorArray(2, om.MFloatVector(7, 8, 9))
print([round(v.x, 1) for v in b.begin()], b.length())
"#,
        &[
            "[(1.0, 'MFloatVector'), (4.0, 'MFloatVector')]",
            "[2.0, 5.0]",
            "[3.0, 6.0]",
            "[1.0, 4.0]",
            "[] []",
            "3.0 1",
            "[7.0, 7.0] 2",
        ],
    );
}
