//! The Python API 1.0 time array: begin/end walks hand back 1.0 times.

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

fn walks() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
a = om.MTimeArray([om.MTime(1.0), om.MTime(2.5), om.MTime(4.0)])
print(a.length(), [t.value for t in a.begin()])
print([t.value for t in a.cbegin()])
print(list(a.end()), list(a.cend()))
total = 0.0
for t in a.begin():
    total += t.value
print(total)
first = a.begin()
print(iter(first) is first, next(first).value, type(next(first)).__module__)
print([t.value for t in a])
empty = om.MTimeArray()
print(list(empty.begin()), empty.length())
a.clear()
print(list(a.begin()), list(a.cbegin()))
"#,
        &[
            "3 [1.0, 2.5, 4.0]",
            "[1.0, 2.5, 4.0]",
            "[] []",
            "7.5",
            "True 1.0 aztek.OpenAztek",
            "[1.0, 2.5, 4.0]",
            "[] 0",
            "[] []",
        ],
    );
}

fn run() {
    walks();
}

#[test]
fn python_api_mtimearray() {
    run();
}
