//! The Python API 1.0 MMatrixArray: the begin/cbegin/end/cend iteration calls.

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
fn python_api_mmatrixarray() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
one = om.MMatrix()
two = om.MMatrix()
two.setElement(0, 0, 2.0)
a = om.MMatrixArray()
a.append(one)
a.append(two)
loop = []
for v in a:
    loop.append((v(0, 0), type(v).__name__))
print(loop)
print([v(0, 0) for v in list(a)])
print([v(0, 0) for v in a.begin()])
print([v(0, 0) for v in a.cbegin()])
print(list(a.end()), list(a.cend()))
it = a.begin(); print(next(it)(0, 0), len(list(it)))
b = om.MMatrixArray(2)
print([v(0, 0) for v in b.begin()], b.length())
"#,
        &[
            "[(1.0, 'MMatrix'), (2.0, 'MMatrix')]",
            "[1.0, 2.0]",
            "[1.0, 2.0]",
            "[1.0, 2.0]",
            "[] []",
            "1.0 1",
            "[1.0, 1.0] 2",
        ],
    );
}
