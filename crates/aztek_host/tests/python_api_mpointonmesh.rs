//! The point on a mesh: its default values and out-argument barycentric coordinates.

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
fn python_api_mpointonmesh() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
p = om.MPointOnMesh()
print(isinstance(p.getPoint(), om.MFloatPoint), isinstance(p.getNormal(), om.MFloatVector))
print(p.getPoint().x, p.getPoint().y, p.getPoint().z, p.getNormal().y)
print(p.faceIndex(), p.triangleIndex(), p.getBarycentricCoords())
u = [0.0]
v = [0.0]
print(p.getBarycentricCoords(u, v) is None, u[0], v[0])
ptr = om.MScriptUtil()
ptr.createFromDouble(0.0)
pu = ptr.asFloatPtr()
pv = ptr.asFloatPtr()
print(p.getBarycentricCoords(pu, pv) is None, om.MScriptUtil.getFloat(pu), om.MScriptUtil.getFloat(pv))
"#,
        &["True True","0.0 0.0 0.0 0.0","-1 -1 (0.0, 0.0)","True 0.0 0.0","True 0.0 0.0"],
    );
}
