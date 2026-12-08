//! The Python API 1.0 script utility: its short and unsigned pointer and array helpers.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn script_util_members() {
    fresh();
    expect(
        r#"
u = om.MScriptUtil(); u.createFromInt(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
p = u.asUintPtr()
print(om.MScriptUtil.getUint2ArrayItem(p, 0, 0), om.MScriptUtil.getUint2ArrayItem(p, 0, 1), om.MScriptUtil.getUint3ArrayItem(p, 1, 0), om.MScriptUtil.getUint4ArrayItem(p, 1, 3))
s = u.asShortPtr()
print(om.MScriptUtil.getShort2ArrayItem(s, 0, 0), om.MScriptUtil.getShort3ArrayItem(s, 0, 2), om.MScriptUtil.getShort4ArrayItem(s, 2, 0))
q = u.asUint2Ptr()
print(om.MScriptUtil.setUint2ArrayItem(q, 0, 1, 42) is None, om.MScriptUtil.getUint2ArrayItem(q, 0, 1))
q3 = u.asUint3Ptr(); om.MScriptUtil.setUint3ArrayItem(q3, 1, 2, 77); print(om.MScriptUtil.getUint3ArrayItem(q3, 1, 2))
q4 = u.asUint4Ptr(); om.MScriptUtil.setUint4ArrayItem(q4, 2, 3, 88); print(om.MScriptUtil.getUint4ArrayItem(q4, 2, 3))
r = u.asShortPtr(); om.MScriptUtil.setShort2ArrayItem(r, 0, 0, -2); print(om.MScriptUtil.getShort2ArrayItem(r, 0, 0))
om.MScriptUtil.setShort3ArrayItem(r, 0, 2, -3); print(om.MScriptUtil.getShort3ArrayItem(r, 0, 2))
om.MScriptUtil.setShort4ArrayItem(r, 2, 3, -4); print(om.MScriptUtil.getShort4ArrayItem(r, 2, 3))
names = ["asUint2Ptr", "asUint3Ptr", "asUint4Ptr", "getShort2ArrayItem", "getShort3ArrayItem", "getShort4ArrayItem", "getUint2ArrayItem", "getUint3ArrayItem", "getUint4ArrayItem", "setShort2ArrayItem", "setShort3ArrayItem", "setShort4ArrayItem", "setUint2ArrayItem", "setUint3ArrayItem", "setUint4ArrayItem"]
print(len([n for n in names if hasattr(om.MScriptUtil, n)]))
"#,
        &[
            "1 2 4 8",
            "1 3 9",
            "True 42",
            "77",
            "88",
            "-2",
            "-3",
            "-4",
            "15",
        ],
    );
}

#[test]
fn python_api_mscriptutil() {
    aztek_init();
    script_util_members();
}
