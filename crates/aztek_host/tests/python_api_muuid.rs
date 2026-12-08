//! The Python API 1.0 MUuid: get writes the sixteen bytes.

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
fn python_api_muuid() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
u = om.MUuid("12345678-1234-1234-1234-123456789ABC")
s = om.MScriptUtil(); p = s.asUcharPtr()
print(u.get(p) is None)
hexed = "".join("%02X" % om.MScriptUtil.getUcharArrayItem(p, i) for i in range(16))
print(hexed, hexed == u.asString().replace("-", ""))
blank = om.MUuid(); q = s.asUcharPtr()
print(blank.get(q) is None, [om.MScriptUtil.getUcharArrayItem(q, i) for i in range(4)])
u.generate(); r = s.asUcharPtr(); u.get(r)
made = "".join("%02X" % om.MScriptUtil.getUcharArrayItem(r, i) for i in range(16))
print(made == u.asString().replace("-", ""), u.valid())
"#,
        &[
            "True",
            "12345678123412341234123456789ABC True",
            "True [0, 0, 0, 0]",
            "True True",
        ],
    );
}
