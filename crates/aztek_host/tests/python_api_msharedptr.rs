//! The Python API 1.0 MSharedPtr: a handle holds one object, answers it, passes attribute reads through and resets.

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
fn python_api_msharedptr() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

print(om.MSharedPtr.className())
empty = om.MSharedPtr()
print(bool(empty), empty.get())
value = om.MVector(1.0, 2.0, 3.0)
p = om.MSharedPtr(value)
print(bool(p), p.get() == value, p.x, p.y, p.z)
copy = om.MSharedPtr(p)
print(bool(copy), copy.get() == value, copy == p)
reset = om.MSharedPtr(None)
print(reset == None, bool(reset))
print(p.reset() is None, bool(p), p.get())
print("COUNT", len([n for n in dir(om.MSharedPtr) if not n.startswith("_")]))
"#,
        &[
            "MSharedPtr",
            "False None",
            "True True 1.0 2.0 3.0",
            "True True True",
            "True False",
            "True False None",
            "COUNT 3",
        ],
    );
}
