//! The Python API 1.0 MFnNurbsCurveData: creating an empty curve data value and its kind.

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
fn python_api_mfnnurbscurvedata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

f = om.MFnNurbsCurveData()
print(f.className(), f.type() == om.MFn.kNurbsCurveData)
obj = f.create()
print(obj.isNull(), f.object() == obj)
print(om.MFnData(obj).type() == om.MFnData.kNurbsCurve)
g = om.MFnNurbsCurveData(obj)
print(g.type() == om.MFn.kNurbsCurveData, g.object() == obj)
try:
    om.MFnNurbsCurveData(om.MObject())
    print("accepted")
except RuntimeError:
    print("bad object")
names = ["create", "type"]
print(all(callable(getattr(om.MFnNurbsCurveData, n)) for n in names))
print("COUNT", len([n for n in dir(om.MFnNurbsCurveData) if not n.startswith("_")]))
"#,
        &[
            "MFnNurbsCurveData True",
            "False True",
            "True",
            "True True",
            "bad object",
            "True",
            "COUNT 33",
        ],
    );
}
