//! The Python API 1.0 MContainerMessage: the published and bound attribute callbacks.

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
fn python_api_mcontainermessage() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

m = om.MContainerMessage
print(m.className())
seen = []
a = m.addPublishAttrCallback(lambda *args: seen.append("publish"), "pub")
b = m.addBoundAttrCallback(lambda *args: seen.append("bound"))
print(isinstance(a, int) and a > 0, isinstance(b, int) and b > 0, a != b)
m.removeCallback(a)
m.removeCallback(b)
print(len(seen))
try:
    m.addPublishAttrCallback(1)
    print("accepted")
except RuntimeError:
    print("bad callback")
try:
    m.addBoundAttrCallback(1)
    print("accepted")
except RuntimeError:
    print("bad bound callback")
print("COUNT", len([n for n in dir(m) if not n.startswith("_")]))
"#,
        &["MContainerMessage", "True True True", "0", "bad callback", "bad bound callback", "COUNT 13"],
    );
}
