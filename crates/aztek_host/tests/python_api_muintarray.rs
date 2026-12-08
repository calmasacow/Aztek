//! The Python API 1.0 MUintArray: the begin/cbegin/end/cend iteration calls.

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
fn python_api_muintarray() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
a = om.MUintArray()
a.append(3); a.append(9)
loop = []
for v in a:
    loop.append(int(v))
print(loop)
print(list(a))
print(list(a.begin()))
print(list(a.cbegin()))
print(list(a.end()), list(a.cend()))
it = a.begin(); print(next(it), len(list(it)))
b = om.MUintArray(2, 7)
print(list(b.begin()), b.length())
"#,
        &[
            "[3, 9]",
            "[3, 9]",
            "[3, 9]",
            "[3, 9]",
            "[] []",
            "3 1",
            "[7, 7] 2",
        ],
    );
}
