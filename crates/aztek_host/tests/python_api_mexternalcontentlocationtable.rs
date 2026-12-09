//! The external-content location table's entries and out arguments.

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
fn python_api_mexternalcontentlocationtable() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
t = om.MExternalContentLocationTable()
print(t.length())
print(t.addEntry("a", "/tmp/a.png") is None, t.addEntry("b", "/tmp/b.png") is None, t.length())
key = om.MString()
loc = om.MString()
print(t.getEntry(0, key, loc) is None, str(key), str(loc))
key2 = [""]
loc2 = [""]
print(t.getEntry(1, key2, loc2) is None, key2[0], loc2[0])
found = om.MString()
print(t.getLocation("b", found) is None, str(found))
try:
    t.getEntry(9, key, loc)
except RuntimeError as e:
    print("index" in str(e))
try:
    t.getLocation("missing", found)
except RuntimeError as e:
    print("entry" in str(e))
copy = om.MExternalContentLocationTable(t)
print(copy.length(), copy.addEntry("c", "/tmp/c.png") is None, t.length())
"#,
        &["0","True True 2","True a /tmp/a.png","True b /tmp/b.png","True /tmp/b.png","True","True","2 True 2"],
    );
}
