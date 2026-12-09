//! The Python API 1.0 MPaintMessage: a vertex-colour callback held and removable through MMessage.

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
fn python_api_mpaintmessage() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

print(issubclass(om.MPaintMessage, om.MMessage))
id = om.MPaintMessage.addVertexColorCallback(lambda path, obj, plug, colors, data: None, "client")
print(isinstance(id, int), id > 0)
om.MMessage.removeCallback(id)
print(om.MPaintMessage.className())
names = ["addVertexColorCallback", "removeCallback"]
print(all(callable(getattr(om.MPaintMessage, n)) for n in names))
print("COUNT", len([n for n in dir(om.MPaintMessage) if not n.startswith("_")]))
"#,
        &[
            "True",
            "True True",
            "MPaintMessage",
            "True",
            "COUNT 12",
        ],
    );
}
