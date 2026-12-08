//! The Python API 1.0 MFnFalloffData: creating a falloff value and running the function it keeps.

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
fn python_api_mfnfalloffdata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

f = om.MFnFalloffData()
print(f.className(), f.type() == om.MFn.kPluginData)
obj = f.create(lambda accessor: "ran:" + str(accessor))
print(obj.isNull(), f.object() == obj)
print(f.call("a"), f.call(7))
g = om.MFnFalloffData(obj)
print(g.call("b"))
empty = om.MFnFalloffData()
try:
    empty.call(1)
    print("accepted")
except RuntimeError:
    print("no function")
try:
    om.MFnFalloffData(om.MObject())
    print("accepted")
except RuntimeError:
    print("bad object")
names = ["create", "call", "type"]
print(all(callable(getattr(om.MFnFalloffData, n)) for n in names))
print("COUNT", len([n for n in dir(om.MFnFalloffData) if not n.startswith("_")]))
"#,
        &[
            "MFnFalloffData True",
            "False True",
            "ran:a ran:7",
            "ran:b",
            "no function",
            "bad object",
            "True",
            "COUNT 34",
        ],
    );
}
