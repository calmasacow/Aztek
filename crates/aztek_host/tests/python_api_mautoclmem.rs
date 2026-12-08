//! maya.OpenMaya.MAutoCLMem: the counted memory handle the OpenCL wrappers pass around, with no device behind it.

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
fn python_api_mautoclmem() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
m = om.MAutoCLMem()
print(m.isNull(), m.get(), m.getReadOnlyRef(), m.getReferenceForAssignment(), bool(m))
m.attach(41)
print(m.isNull(), m.get(), bool(m))
copy = om.MAutoCLMem(m)
print(copy == m, copy.get() == 41, copy == 41, copy == 42)
moved = om.MAutoCLMem(5, 0)
print(moved.get())
other = om.MAutoCLMem()
other.attach(7)
m.swap(other)
print(m.get(), other.get())
print(other == m, other != m)
print(m.detach(), m.isNull())
m.attach(9)
m.reset()
print(m.isNull(), m == om.MAutoCLMem())
empty = om.MAutoCLMem()
print(empty < m, bool(empty), empty.getReadOnlyRef() is None)
"#,
        &[
            "True None None None False",
            "False 41 True",
            "True True True False",
            "5",
            "7 41",
            "False True",
            "7 True",
            "True True",
            "False False True",
        ],
    );
}
