//! maya.OpenMaya.MDoubleArray: iterating the doubles it holds through begin/end and plain Python iteration.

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
a = om.MDoubleArray([1.5, -2.25, 0.0])
print(list(a), list(a.begin()), list(a.cbegin()))
print([x for x in a])
print(a.begin() != a.end(), a.cbegin() == a.begin(), a.cend() == a.end())
print(list(a.end()), list(a.cend()))
it = a.begin()
print(next(it), a.begin() != it, it != a.begin())
a[1] = 8.5
print(list(a.begin()))
empty = om.MDoubleArray()
print(empty.begin() == empty.end(), list(empty))
a.append(4.75)
print(len(list(a)), list(a.cbegin())[-1])
print(sum(a.begin()))
"#,
        &[
            "[1.5, -2.25, 0.0] [1.5, -2.25, 0.0] [1.5, -2.25, 0.0]",
            "[1.5, -2.25, 0.0]",
            "True True True",
            "[] []",
            "1.5 True True",
            "[1.5, 8.5, 0.0]",
            "True []",
            "4 4.75",
            "14.75",
        ],
    );
}

#[test]
fn python_api_mdoublearray() {
    aztek_init();
    iteration();
}
