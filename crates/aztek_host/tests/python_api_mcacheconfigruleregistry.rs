//! The Python API 1.0 MCacheConfigRuleRegistry: registering and removing a named rule-filter creator, and the
//! callable-script flag.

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
fn python_api_mcacheconfigruleregistry() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

r = om.MCacheConfigRuleRegistry
print(r.className(), r.registeringCallableScript())
r.setRegisteringCallableScript()
print(r.registeringCallableScript())
made = []
r.registerFilter("testRule", lambda: made.append("made"))
r.unregisterFilter("testRule")
print(made)
try:
    r.unregisterFilter("testRule")
    print("accepted")
except RuntimeError:
    print("unknown filter")
try:
    r.registerFilter("", lambda: None)
    print("accepted")
except RuntimeError:
    print("empty name")
try:
    r.registerFilter("testRule", 1)
    print("accepted")
except RuntimeError:
    print("bad creator")
print("COUNT", len([n for n in dir(r) if not n.startswith("_")]))
"#,
        &[
            "MCacheConfigRuleRegistry False",
            "True",
            "[]",
            "unknown filter",
            "empty name",
            "bad creator",
            "COUNT 5",
        ],
    );
}
