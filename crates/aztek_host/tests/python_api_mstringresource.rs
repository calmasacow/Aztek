//! The Python API 1.0 MStringResource: a registered string answers its default, an unregistered one answers the empty
//! string with a failure status.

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
fn python_api_mstringresource() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

r = om.MStringResource
print(r.className())
rid = ("pluginDemo", "greeting", "Hello")
st = om.MStatus()
print(r.registerString(rid).statusCode() == om.MStatus.kSuccess)
print(str(r.getString(rid, st)), st.error())
missing = ("pluginDemo", "absent", "")
st = om.MStatus()
print(repr(str(r.getString(missing, st))), st.error())
class Id:
    pass
i = Id()
i.pluginId = "pluginDemo"
i.key = "greeting"
i.defaultValue = "ignored"
st = om.MStatus()
print(str(r.getString(i, st)), st.error())
rest = om.MStringResource()
print(isinstance(rest, om.MStringResource))
print("COUNT", len([n for n in dir(r) if not n.startswith("_")]))
"#,
        &[
            "MStringResource",
            "True",
            "Hello False",
            "'' True",
            "Hello False",
            "True",
            "COUNT 3",
        ],
    );
}
