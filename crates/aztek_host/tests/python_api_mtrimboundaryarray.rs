//! The Python API 1.0 trim boundary array: boundaries held and read back as object arrays.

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

fn array_members() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MTrimBoundaryArray()
print(type(a).__name__, a.length(), a.size(), len(a), a.className())
print(a.reserve(8) is None, a.length())
b = om.MObjectArray()
print(a.append(b) is None, a.length(), a[0].length(), a.get(0).length())
one = om.MObjectArray()
one.append(om.MObject())
print(a.insert(one, 0) is None, a.length(), a[0].length(), a[1].length())
print(a.set(one, 1) is None, a[1].length())
print(a.remove(0) is None, a.length(), a[0].length())
merged = a.getMergedBoundary(0)
print(type(merged).__name__, merged.isNull())
c = om.MTrimBoundaryArray()
print(c.copy(a) is None, c.length(), c[0].length())
it = c.begin()
print(it == c.cbegin(), next(it).length())
print(c.end() == c.cend(), c.begin() != c.end())
try:
    next(it)
    print("more")
except StopIteration:
    print("done")
print(c.assign(a) is None, c.length())
print(a.clear() is None, a.length())
two = om.MObjectArray(); two.append(om.MObject()); two.append(om.MObject())
a.append(two)
print(a.getMergedBoundary(0).isNull(), a[0].length())
try:
    a.getMergedBoundary(5)
    print("no failure")
except RuntimeError:
    print("no element")
empty = om.MObjectArray(); a.append(empty)
try:
    a.getMergedBoundary(1)
    print("no failure")
except RuntimeError as e:
    print("NULL" in str(e))
"#,
        &[
            "MTrimBoundaryArray 0 0 0 MTrimBoundaryArray",
            "True 0",
            "True 1 0 0",
            "True 2 1 0",
            "True 1",
            "True 1 1",
            "MObject True",
            "True 1 1",
            "True 1",
            "True True",
            "done",
            "True 1",
            "True 0",
            "True 2",
            "no element",
            "True",
        ],
    );
}

fn rejects_other_elements() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MTrimBoundaryArray()
try:
    a.append([1, 2, 3])
    print("accepted")
except RuntimeError:
    print("rejected")
print(a.length())
"#,
        &["rejected", "0"],
    );
}

#[test]
fn trim_boundary_array_python1() {
    array_members();
    rejects_other_elements();
}
