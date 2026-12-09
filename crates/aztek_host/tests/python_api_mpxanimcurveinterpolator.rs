//! The Python API 1.0 MPxAnimCurveInterpolator: the flags, the initialize hook and the pure evaluate call.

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
fn python_api_mpxanimcurveinterpolator() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaAnim as oma
import maya.OpenMayaMPx as ompx

print(ompx.MPxAnimCurveInterpolator.kEvaluateAtKey, ompx.MPxAnimCurveInterpolator.kLockType)
i = ompx.MPxAnimCurveInterpolator()
print(i.initialize(None, 3) is None)
print(i.typeId() == oma.MFnAnimCurve.kTangentFixed, i.typeName())
try:
    i.evaluate(om.MTime(1.0))
    print("no error")
except RuntimeError:
    print("not implemented")
class Interp(ompx.MPxAnimCurveInterpolator):
    def evaluate(self, val):
        return 2.5
j = Interp()
print(j.evaluate(om.MTime(2.0)))
names = ["initialize", "evaluate", "typeId", "typeName"]
print(all(callable(getattr(ompx.MPxAnimCurveInterpolator, n)) for n in names))
print("COUNT", len([n for n in dir(ompx.MPxAnimCurveInterpolator) if not n.startswith("_")]))
"#,
        &[
            "1 2",
            "True",
            "True ",
            "not implemented",
            "2.5",
            "True",
            "COUNT 6",
        ],
    );
}
