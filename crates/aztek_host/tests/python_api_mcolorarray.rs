//! maya.OpenMaya.MColorArray: iterating the colours it holds through begin/end and plain Python iteration.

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
def rgba(c):
    return (round(c.r, 2), round(c.g, 2), round(c.b, 2), round(c.a, 2))
a = om.MColorArray([om.MColor(0.1, 0.2, 0.3, 1.0), om.MColor(0.4, 0.5, 0.6, 1.0)])
print([rgba(c) for c in a])
print([rgba(c) for c in list(a)])
print([rgba(c) for c in a.begin()])
print([rgba(c) for c in a.cbegin()])
print(a.begin() != a.end(), a.cbegin() == a.begin(), a.cend() == a.end())
print([rgba(c) for c in a.end()], [rgba(c) for c in a.cend()])
it = a.begin()
print(rgba(next(it)), a.begin() != it, it != a.begin())
a[0] = om.MColor(0.9, 0.8, 0.7, 0.6)
print([rgba(c) for c in a])
empty = om.MColorArray()
print(empty.begin() == empty.end(), list(empty.begin()))
a.append(om.MColor(0.2, 0.2, 0.2, 0.2))
print(len(list(a.begin())), rgba(list(a.cbegin())[-1]))
"#,
        &[
            "[(0.1, 0.2, 0.3, 1.0), (0.4, 0.5, 0.6, 1.0)]",
            "[(0.1, 0.2, 0.3, 1.0), (0.4, 0.5, 0.6, 1.0)]",
            "[(0.1, 0.2, 0.3, 1.0), (0.4, 0.5, 0.6, 1.0)]",
            "[(0.1, 0.2, 0.3, 1.0), (0.4, 0.5, 0.6, 1.0)]",
            "True True True",
            "[] []",
            "(0.1, 0.2, 0.3, 1.0) True True",
            "[(0.9, 0.8, 0.7, 0.6), (0.4, 0.5, 0.6, 1.0)]",
            "True []",
            "3 (0.2, 0.2, 0.2, 0.2)",
        ],
    );
}

#[test]
fn python_api_mcolorarray() {
    aztek_init();
    iteration();
}
