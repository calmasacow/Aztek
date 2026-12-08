//! The Python API 1.0 MAutoCLKernel: the borrowed handle, attach, detach, comparison and reset, with no device behind it.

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
fn python_api_mautoclkernel() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

k = om.MAutoCLKernel()
print(k.className(), k.isNull(), bool(k), k.get(), k.getReadOnlyRef(), k.getReferenceForAssignment())
k.attach(42)
print(k.isNull(), bool(k), k.get(), k.getReadOnlyRef(), k.getReferenceForAssignment())
c = om.MAutoCLKernel(k)
print(c == k, c == 42, c != k)
other = om.MAutoCLKernel(7)
print(other < k)
other.swap(k)
print(k.get(), other.get())
print(k.detach(), k.isNull(), k.get())
k.attach(5)
print(k.reset() is None, k.isNull(), k.get())
direct = om.MAutoCLKernel(1, om.MAutoCLKernel.NoRef())
print(direct.get(), direct == 1)
"#,
        &[
            "MAutoCLKernel True False None None None",
            "False True 42 42 42",
            "True True False",
            "True",
            "7 42",
            "7 True None",
            "True True None",
            "1 True",
        ],
    );
}
