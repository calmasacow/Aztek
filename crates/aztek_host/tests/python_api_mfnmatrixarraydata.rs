//! The Python API 1.0 MFnMatrixArrayData: making, reading, writing and copying a matrix array value.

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
fn python_api_mfnmatrixarraydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

fn = om.MFnMatrixArrayData()
print(fn.className(), fn.type() == om.MFn.kMatrixArrayData)
obj = fn.create()
print(obj.isNull(), fn.length(), om.MFnData(obj).type() == om.MFnData.kMatrixArray)
m1 = om.MMatrix(); m1[0][3] = 1.5
m2 = om.MMatrix(); m2[1][3] = 2.5
source = om.MMatrixArray(); source.append(m1); source.append(m2)
made = fn.create(source)
print(made.isNull(), fn.length(), fn[0][0][3], fn[1][1][3])
out = om.MMatrixArray()
print(fn.copyTo(out) is None, out.length(), out[0][0][3])
print(fn.set(m2, 0) is None, fn[0][1][3])
fn[1] = m1
print(fn[1][0][3])
fn[0][0][3] = 7.0
print(fn[0][0][3])
fn.set(om.MMatrixArray([m1]))
print(fn.length(), fn[0][0][3])
values = fn.array()
print(values.length(), values[0][0][3])
other = om.MFnMatrixArrayData(made)
print(other.length(), other[0][0][3], other.type() == om.MFn.kMatrixArrayData)
try:
    fn.set(m1, 9)
    print("accepted")
except RuntimeError:
    print("bad index")
"#,
        &[
            "MFnMatrixArrayData True",
            "False 0 True",
            "False 2 1.5 2.5",
            "True 2 1.5",
            "True 2.5",
            "1.5",
            "7.0",
            "1 1.5",
            "1 1.5",
            "1 1.5 True",
            "bad index",
        ],
    );
}
