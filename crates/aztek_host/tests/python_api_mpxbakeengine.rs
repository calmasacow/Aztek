//! The bake engine base: transparency, UV range and the overridable bake call.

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
fn python_api_mpxbakeengine() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
e = mpx.MPxBakeEngine()
print(e.setNeedTransparency(True) is None)
mn = om.MFloatArray()
mx = om.MFloatArray()
print(e.getUVRange(mn, mx) is None, list(mn), list(mx))
try:
    e.bake(None, None, None, om.MImage())
except RuntimeError as err:
    print("subclass" in str(err))
class E(mpx.MPxBakeEngine):
    def bake(self, objectPath, cameraPath, samplePlug, bakeResult):
        return om.MStatus(om.MStatus.kSuccess)
print(E().bake(None, None, None, om.MImage()).statusCode() == om.MStatus.kSuccess)
"#,
        &["True","True [0.0, 0.0] [1.0, 1.0]","True","True"],
    );
}
