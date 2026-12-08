//! The Python API 1.0 MFnTypedAttribute: the attribute default data.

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
fn python_api_mfntypedattribute() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
seed = om.MFnStringData().create("seed")
fn = om.MFnTypedAttribute()
fn.create("typedStr", "tstr", om.MFnData.kString, seed)
print(fn.attrType() == om.MFnData.kString)
out = om.MObject(); print(fn.getDefault(out) is None, out.isNull(), om.MFnStringData(out).string())
changed = om.MFnStringData().create("changed")
print(fn.setDefault(changed) is None)
again = om.MObject(); print(fn.getDefault(again) is None, om.MFnStringData(again).string())
plain = om.MFnTypedAttribute(); plain.create("otherStr", "ostr", om.MFnData.kString)
empty = om.MObject(); print(plain.getDefault(empty) is None, empty.isNull())
m = om.MMatrix(); m.setElement(0, 0, 3.0)
matrix = om.MFnMatrixData().create(m)
fm = om.MFnTypedAttribute(); fm.create("typedMat", "tmat", om.MFnData.kMatrix, matrix)
mo = om.MObject(); print(fm.getDefault(mo) is None, om.MFnMatrixData(mo).matrix()(0, 0))
"#,
        &[
            "True",
            "True False seed",
            "True",
            "True changed",
            "True True",
            "True 3.0",
        ],
    );
}
