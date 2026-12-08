//! The Python API 1.0 MFnVectorArrayData: making, reading, writing and copying a vector array value.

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
fn python_api_mfnvectorarraydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

fn = om.MFnVectorArrayData()
print(fn.className(), fn.type() == om.MFn.kVectorArrayData)
obj = fn.create()
print(obj.isNull(), fn.length(), om.MFnData(obj).type() == om.MFnData.kVectorArray)
source = om.MVectorArray()
source.append(om.MVector(1, 2, 3)); source.append(om.MVector(4, 5, 6))
made = fn.create(source)
print(made.isNull(), fn.length(), fn[0].x, fn[1].z)
out = om.MVectorArray()
print(fn.copyTo(out) is None, out.length(), out[0].y)
print(fn.set(om.MVector(7, 8, 9), 0) is None, fn[0].x, fn[0].y, fn[0].z)
fn[1] = om.MVector(10, 11, 12)
print(fn[1].x, fn[1].y, fn[1].z)
fn.set(om.MVectorArray([om.MVector(1, 1, 1)]))
print(fn.length(), fn[0].x)
values = fn.array()
print(values.length(), values[0].y)
other = om.MFnVectorArrayData(made)
print(other.length(), other[0].x, other.type() == om.MFn.kVectorArrayData)
try:
    fn.set(om.MVector(1, 2, 3), 9)
    print("accepted")
except RuntimeError:
    print("bad index")
"#,
        &[
            "MFnVectorArrayData True",
            "False 0 True",
            "False 2 1.0 6.0",
            "True 2 2.0",
            "True 7.0 8.0 9.0",
            "10.0 11.0 12.0",
            "1 1.0",
            "1 1.0",
            "1 1.0 True",
            "bad index",
        ],
    );
}
