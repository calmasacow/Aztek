//! The Python API 1.0 MCameraSetMessage: the camera-layer and camera-changed callbacks.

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
fn python_api_mcamerasetmessage() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

m = om.MCameraSetMessage
print(m.className())
a = m.addCameraLayerCallback(lambda *args: None)
b = m.addCameraChangedCallback(lambda *args: None, "changed")
print(isinstance(a, int) and a > 0, isinstance(b, int) and b > 0, a != b)
m.removeCallback(a)
m.removeCallback(b)
try:
    m.addCameraLayerCallback(1)
    print("accepted")
except RuntimeError:
    print("bad callback")
try:
    m.addCameraChangedCallback(1)
    print("accepted")
except RuntimeError:
    print("bad changed callback")
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &["MCameraSetMessage", "True True True", "bad callback", "bad changed callback", "COUNT 13"],
    );
}
