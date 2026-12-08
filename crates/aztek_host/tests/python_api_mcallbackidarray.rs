//! The Python API 1.0 callback id array: begin/end walks and the values they hand out.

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
a = om.MCallbackIdArray([4, 5, 6])
print(list(a), list(a.begin()), list(a.cbegin()))
print(list(a.end()), list(a.cend()))
total = 0
for value in a.begin():
    total += value
print(total, a.length())
first = a.begin()
print(iter(first) is first, next(first), next(first))
print(list(iter(a)) == list(a))
empty = om.MCallbackIdArray()
print(list(empty.begin()), list(empty.end()), empty.length())
a.append(7)
print([v for v in a.cbegin()])
a.clear()
print(list(a.begin()), list(a))
"#,
        &[
            "[4, 5, 6] [4, 5, 6] [4, 5, 6]",
            "[] []",
            "15 3",
            "True 4 5",
            "True",
            "[] [] 0",
            "[4, 5, 6, 7]",
            "[] []",
        ],
    );
}

fn run() {
    walks();
}

#[test]
fn python_api_mcallbackidarray() {
    run();
}
