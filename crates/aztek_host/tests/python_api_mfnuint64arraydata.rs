//! maya.OpenMaya.MFnUInt64ArrayData: an array of 64-bit unsigned numbers as a data object.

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
fn python_api_mfnuint64arraydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
fn = om.MFnUInt64ArrayData()
obj = fn.create()
print(obj.isNull(), fn.className(), fn.type() == om.MFn.kUInt64ArrayData)
print(fn.length(), list(fn.array()))
values = om.MUint64Array()
values.append(0)
values.append(4294967296)
print(fn.set(values).statusCode(), fn.length(), fn[1])
big = 2 ** 64 - 1
print(fn.set(big, 0).statusCode(), fn[0])
wrapped = om.MUint64Array()
wrapped.append(-1)
print(wrapped[0] == big)
copy = om.MUint64Array()
print(fn.copyTo(copy).statusCode(), list(copy))
read = fn.array()
print(type(read).__name__, read.length(), read[0] == big)
made = fn.create(om.MUint64Array([7, 18446744073709551615]))
print(fn.length(), fn[0], fn[1])
again = om.MFnUInt64ArrayData(obj)
print(again.length(), again[1])
print(om.MFnUInt64ArrayData.className())
"#,
        &[
            "False MFnUInt64ArrayData True",
            "0 []",
            "0 2 4294967296",
            "0 18446744073709551615",
            "True",
            "0 [18446744073709551615, 4294967296]",
            "MUint64Array 2 True",
            "2 7 18446744073709551615",
            "2 4294967296",
            "MFnUInt64ArrayData",
        ],
    );
}
