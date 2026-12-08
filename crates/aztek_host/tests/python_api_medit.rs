//! The Python API 1.0 MEdit: the edit-kind constants and the edit state a script can set.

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
fn python_api_medit() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

e = om.MEdit()
print(e.className(), e.editType() == om.MEdit.kNullEdit, repr(e.getString()))
print(e.isApplied(), e.isFailed(), e.isTopLevel(), e.hasEditData(), e.matches(None))
print(e.setApplied(True) is None, e.isApplied())
print(e.setFailed(True) is None, e.isFailed())
print(e.setApplied(False) is None, e.isApplied(), e.setFailed(False) is None, e.isFailed())
print([e.kNullEdit, e.kSetAttrEdit, e.kConnectDisconnectEdit, e.kAddRemoveAttrEdit, e.kParentEdit, e.kFcurveEdit])
"#,
        &[
            "MEdit True ''",
            "False False True False False",
            "True True",
            "True True",
            "True False True False",
            "[0, 1, 2, 3, 4, 5]",
        ],
    );
}
