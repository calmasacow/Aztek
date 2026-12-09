//! The Python API 1.0 MGraphNodeIterator: the empty cluster walk.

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
fn python_api_mgraphnodeiterator() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

it = om.MGraphNodeIterator()
print(it.isDone(), it.isDone() is True)
n = it.currentEvaluationNode()
print(type(n).__name__, n.parentCount(), n.childCount())
print(it.next() is None, it.reset() is None, it.isDone())
u = om.MScriptUtil()
u.createFromInt(0)
p = u.asIntPtr()
print(it.isDone(p), n.iterator(p).isDone())
print(om.MGraphNodeIterator.className())
"#,
        &[
            "True True",
            "MEvaluationNode 0 0",
            "True True True",
            "True True",
            "MGraphNodeIterator",
        ],
    );
}
