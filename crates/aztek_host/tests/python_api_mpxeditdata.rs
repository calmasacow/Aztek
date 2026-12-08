//! The Python API 1.0 MPxEditData: equal and less-than answers taken from the subclass's perform calls.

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
fn python_api_mpxeditdata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaMPx as mpx

class Edit(mpx.MPxEditData):
    def __init__(self, value):
        mpx.MPxEditData.__init__(self)
        self.value = value
    def performIsEqual(self, other):
        return isinstance(other, Edit) and self.value == other.value
    def performIsLessThan(self, other):
        return isinstance(other, Edit) and self.value < other.value

a = Edit(1)
b = Edit(2)
c = Edit(1)
print(a.isEqual(c), a.isEqual(b), a.isLessThan(b), b.isLessThan(a))
print(isinstance(a, mpx.MPxEditData))
try:
    mpx.MPxEditData().isEqual(a)
    print("accepted")
except (RuntimeError, NotImplementedError):
    print("base has no answer")
try:
    mpx.MPxEditData().isLessThan(a)
    print("accepted")
except (RuntimeError, NotImplementedError):
    print("base has no answer")
names = ["isEqual", "isLessThan", "performIsEqual", "performIsLessThan"]
print(all(callable(getattr(mpx.MPxEditData, n)) for n in names))
print(mpx.MPxEditData.className())
print("COUNT", len([n for n in dir(mpx.MPxEditData) if not n.startswith("_")]))
"#,
        &[
            "True False True False",
            "True",
            "base has no answer",
            "base has no answer",
            "True",
            "MPxEditData",
            "COUNT 0",
        ],
    );
}
