//! The Python API 1.0 enum attribute: field lookup and the stored default.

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

fn defaults() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnEnumAttribute()
obj = fn.create("mood", "md", 0)
for name, value in (("calm", 0), ("busy", 1), ("tired", 2)):
    fn.addField(name, value)
print(fn.fieldIndex("calm"), fn.fieldIndex("busy"), fn.fieldIndex("tired"))
print(fn.getDefault(), fn.defaultValue(), fn.getMin(), fn.getMax())
print(fn.setDefault(2) is fn, fn.getDefault(), fn.defaultValue())
print(fn.setDefault("busy") is fn, fn.getDefault(), fn.defaultValue())
print(fn.setDefaultByName("tired") is fn, fn.defaultValue())
other = om.MFnEnumAttribute(obj)
print(other.fieldIndex("busy"), other.defaultValue())
try:
    fn.fieldIndex("missing")
except RuntimeError as e:
    print("failed", "missing" in str(e))
try:
    fn.setDefault(9)
except RuntimeError:
    print("range")
second = om.MFnEnumAttribute()
second.create("grade", "gr", 1)
second.addField("low", 0)
second.addField("high", 1)
print(second.getDefault(), second.defaultValue(), second.fieldIndex("high"))
"#,
        &[
            "0 1 2",
            "0 calm 0 2",
            "True 2 tired",
            "True 1 busy",
            "True tired",
            "1 tired",
            "failed True",
            "range",
            "1 high 1",
        ],
    );
}

fn run() {
    defaults();
}

#[test]
fn python_api_mfnenumattribute() {
    run();
}
