//! maya.OpenMaya.MFnFloatVectorArrayData: an array of float vectors as a data object.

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
fn python_api_mfnfloatvectorarraydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
fn = om.MFnFloatVectorArrayData()
obj = fn.create()
print(obj.isNull(), fn.className(), fn.type() == om.MFn.kFloatVectorArrayData)
print(fn.length(), list(fn.array()))
values = om.MFloatVectorArray()
values.append(om.MFloatVector(1.0, 2.0, 3.0))
values.append(om.MFloatVector(4.0, 5.0, 6.0))
print(fn.set(values).statusCode(), fn.length())
print(round(fn[0].x, 1), round(fn[1].z, 1))
print(fn.set(om.MFloatVector(9.0, 8.0, 7.0), 1).statusCode(), round(fn[1].x, 1), round(fn[1].y, 1))
copy = om.MFloatVectorArray()
print(fn.copyTo(copy).statusCode(), copy.length(), round(copy[1].z, 1))
read = fn.array()
print(type(read).__name__, read.length(), round(read[1].y, 1))
made = fn.create(om.MFloatVectorArray([om.MFloatVector(0.5, 0.25, 0.125)]))
print(fn.length(), round(fn[0].x, 3), round(fn[0].z, 3))
again = om.MFnFloatVectorArrayData(obj)
print(again.length(), round(again[0].x, 1))
print(om.MFnFloatVectorArrayData.className())
"#,
        &[
            "False MFnFloatVectorArrayData True",
            "0 []",
            "0 2",
            "1.0 6.0",
            "0 9.0 8.0",
            "0 2 7.0",
            "MFloatVectorArray 2 8.0",
            "1 0.5 0.125",
            "2 1.0",
            "MFnFloatVectorArrayData",
        ],
    );
}
