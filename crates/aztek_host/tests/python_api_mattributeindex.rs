//! maya.OpenMaya.MAttributeIndex: a single index value or the two ends of a range.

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
    // The calls that must fail are expected to raise and leave one API error line each.
    let errors: Vec<&String> = l
        .iter()
        .filter(|(k, _)| *k == 2)
        .map(|(_, t)| t)
        .filter(|t| !t.starts_with("# Error: RuntimeError: (kFailure): The index"))
        .collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn index() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
I = om.MAttributeIndex
print(I.kInteger, I.kFloat, I.className())
a = I()
print(a.type(), a.hasRange(), a.hasValidRange(), a.hasLowerBound(), a.hasUpperBound(), a.isBounded())
u = om.MScriptUtil(); u.createFromInt(9); p = u.asIntPtr()
try:
    a.getValue(p)
except RuntimeError as e:
    print("no value", "(kFailure)" in str(e))

print(a.setValue(7), a.type(), a.hasRange(), a.isBounded())
a.getValue(p)
print(u.getInt(p))
print(a.setValue(2.5), a.type(), a.hasRange(), a.isBounded())
d = om.MScriptUtil(); d.createFromDouble(0); dp = d.asDoublePtr()
a.getValue(dp)
print(d.getDouble(dp))
try:
    a.getValue(p)
except RuntimeError as e:
    print("wrong type", "(kFailure)" in str(e))

print(a.setType(I.kInteger), a.type(), a.isBounded())
try:
    a.getValue(p)
except RuntimeError:
    print("cleared")

b = I()
print(b.setLower(2), b.type(), b.hasRange(), b.hasValidRange(), b.hasLowerBound(), b.hasUpperBound(), b.isBounded())
b.getLower(p)
print(u.getInt(p))
try:
    b.getUpper(p)
except RuntimeError as e:
    print("no upper", "(kFailure)" in str(e))
print(b.setUpper(9), b.hasRange(), b.hasValidRange(), b.hasLowerBound(), b.hasUpperBound(), b.isBounded())
b.getUpper(p)
print(u.getInt(p))
print(b.setLower(12), b.hasValidRange())
print(b.setValue(4), b.hasRange(), b.isBounded())
b.getValue(p)
print(u.getInt(p))

c = I(3)
print(c.type(), c.isBounded())
c.getValue(p)
print(u.getInt(p))
f = I(1.5)
print(f.type(), f.isBounded())
f.getValue(dp)
print(d.getDouble(dp))

g = I(b)
print(g.type(), g.isBounded())
g.getValue(p)
print(u.getInt(p))
h = I()
print(h.assign(f), h.type(), h.isBounded())
h.getValue(dp)
print(d.getDouble(dp))
"#,
        &[
            "0 1 MAttributeIndex",
            "0 False True False False False",
            "no value True",
            "None 0 False True",
            "7",
            "None 1 False True",
            "2.5",
            "wrong type True",
            "None 0 False",
            "cleared",
            "None 0 True True True False False",
            "2",
            "no upper True",
            "None True True True True True",
            "9",
            "None False",
            "None False True",
            "4",
            "0 True",
            "3",
            "1 True",
            "1.5",
            "0 True",
            "4",
            "None 1 True",
            "1.5",
        ],
    );
}

#[test]
fn python_api_mattributeindex() {
    aztek_init();
    index();
}
