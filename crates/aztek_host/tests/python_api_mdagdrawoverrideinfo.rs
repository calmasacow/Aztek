//! The Python API 1.0 MDAGDrawOverrideInfo: the display-type and level-of-detail constants.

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
fn python_api_mdagdrawoverrideinfo() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

d = om.MDAGDrawOverrideInfo
print(d.kDisplayTypeNormal, d.kDisplayTypeReference, d.kDisplayTypeTemplate)
print(d.kLODFull, d.kLODBoundingBox)
print(isinstance(d(), d))
print("COUNT", len([n for n in dir(d) if not n.startswith("_")]))
"#,
        &["0 1 2", "0 1", "True", "COUNT 5"],
    );
}
