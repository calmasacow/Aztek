//! maya.OpenMaya.MPointArray: iterating the points it holds through begin/end and plain Python iteration.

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

fn iteration() {
    expect(
        r#"
import maya.OpenMaya as om
def p(q):
    return (round(q.x, 3), round(q.y, 3), round(q.z, 3), round(q.w, 3))
a = om.MPointArray([om.MPoint(1.0, 2.0, 3.0), om.MPoint(-4.5, 0.25, 8.0)])
print([p(q) for q in a], [p(q) for q in list(a.begin())], [p(q) for q in list(a.cbegin())])
print([p(q) for q in a.begin()])
print(a.begin() != a.end(), a.cbegin() == a.begin(), a.cend() == a.end())
print([p(q) for q in a.end()], list(a.cend()))
it = a.begin()
print(p(next(it)), a.begin() != it)
a[0] = om.MPoint(9.0, 8.0, 7.0)
print([p(q) for q in a])
empty = om.MPointArray()
print(empty.begin() == empty.end(), list(empty.begin()))
a.append(om.MPoint(0.5, 0.5, 0.5))
print(len(list(a)), p(list(a.cbegin())[-1]))
print([round(q.x, 3) for q in a.begin()])
"#,
        &[
            "[(1.0, 2.0, 3.0, 1.0), (-4.5, 0.25, 8.0, 1.0)] [(1.0, 2.0, 3.0, 1.0), (-4.5, 0.25, 8.0, 1.0)] [(1.0, 2.0, 3.0, 1.0), (-4.5, 0.25, 8.0, 1.0)]",
            "[(1.0, 2.0, 3.0, 1.0), (-4.5, 0.25, 8.0, 1.0)]",
            "True True True",
            "[] []",
            "(1.0, 2.0, 3.0, 1.0) True",
            "[(9.0, 8.0, 7.0, 1.0), (-4.5, 0.25, 8.0, 1.0)]",
            "True []",
            "3 (0.5, 0.5, 0.5, 1.0)",
            "[9.0, -4.5, 0.5]",
        ],
    );
}

#[test]
fn python_api_mpointarray() {
    aztek_init();
    iteration();
}
