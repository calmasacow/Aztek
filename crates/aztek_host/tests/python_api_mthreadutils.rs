//! The Python API 1.0 MThreadUtils: the thread count, the cache-line size and the thread-pool sync hook.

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
fn python_api_mthreadutils() {
    aztek_init();
    expect(
        r#"
import os
import maya.OpenMaya as om

u = om.MThreadUtils
print(u.className())
n = u.getNumThreads()
print(isinstance(n, int) and n >= 1, n == (os.cpu_count() or 1))
print(u.syncNumOpenMPThreads() is None)
print(u.getCacheLineSize(), u.getCacheLineSize() in (32, 64, 128))
print("COUNT", len([x for x in dir(u) if not x.startswith("_")]))
"#,
        &["MThreadUtils", "True True", "True", "64 True", "COUNT 4"],
    );
}
