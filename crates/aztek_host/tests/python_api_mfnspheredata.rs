//! The 1.0 sphere data function set: creation, radius and type.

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
fn python_api_mfnspheredata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
d = om.MFnSphereData()
o = d.create()
print(isinstance(o, om.MObject), d.type() == om.MFnData.kSphere, d.radius())
print(d.setRadius(2.5) is None, d.radius())
d2 = om.MFnSphereData(o)
print(d2.radius(), om.MFnData(o).type() == om.MFnData.kSphere)
status = om.MStatus(om.MStatus.kFailure)
print(d.radius(status), status.statusCode() == om.MStatus.kSuccess)
print(om.MFnSphereData.className())
other = om.MFnSphereData()
o2 = other.create(0.25)
print(other.radius(), d2.radius())
try:
    om.MFnSphereData(om.MObject())
    print("no failure")
except RuntimeError:
    print(True)
"#,
        &["True True 1.0","True 2.5","2.5 True","2.5 True","MFnSphereData","0.25 2.5","True"],
    );
}
