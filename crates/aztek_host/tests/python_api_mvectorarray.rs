//! maya.OpenMaya.MVectorArray: walking its vectors with a for loop and with its begin/end cursors.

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
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
empty = om.MVectorArray()
print(empty.begin() == empty.end(), list(empty))

arr = om.MVectorArray()
arr.append(om.MVector(1, 2, 3))
arr.append(om.MVector(4, 5, 6))
print(len(arr), [(round(v.x, 1), round(v.y, 1), round(v.z, 1)) for v in arr])
print([round(v.x, 1) for v in list(arr)])

it = arr.begin()
print(type(it).__name__, next(it).x, next(it).y)
try:
    next(it)
except StopIteration:
    print("stop")

print(arr.begin() == arr.cbegin(), arr.end() == arr.cend(), arr.begin() != arr.end())
print([round(v.x, 1) for v in arr.begin()], len(list(arr.begin())))

start = arr.begin()
arr.insert(om.MVector(7, 8, 9), 0)
print(round(next(start).x, 1), len(arr))

full = om.MVectorArray(2, om.MVector(0, 1, 0))
print(len(full), [round(v.y, 1) for v in full], full.end() == full.cend())
"#,
        &[
            "True []",
            "2 [(1.0, 2.0, 3.0), (4.0, 5.0, 6.0)]",
            "[1.0, 4.0]",
            "_ArrayCursor 1.0 5.0",
            "stop",
            "True True True",
            "[1.0, 4.0] 2",
            "7.0 3",
            "2 [1.0, 1.0] True",
        ],
    );
}

#[test]
fn vector_array_iteration() {
    iteration();
}
