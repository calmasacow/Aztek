//! The mesh data function set: creation, type and class name.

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
fn python_api_mfnmeshdata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
d = om.MFnMeshData()
o = d.create()
print(isinstance(o, om.MObject), d.type() == om.MFnData.kMesh, om.MFnData(o).type() == om.MFnData.kMesh)
print(d.className())
d2 = om.MFnMeshData(o)
print(d2.type() == om.MFnData.kMesh)
status = om.MStatus(om.MStatus.kFailure)
print(isinstance(d.create(status), om.MObject), status.statusCode() == om.MStatus.kSuccess)
try:
    om.MFnMeshData(om.MObject())
except RuntimeError:
    print(True)
"#,
        &["True True True","MFnMeshData","True","True True","True"],
    );
}
