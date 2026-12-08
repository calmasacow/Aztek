//! maya.OpenMaya.MFnUintArrayData: the unsigned array data object, its element writes and its out-parameter calls.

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
fn python_api_mfnuintarraydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
d = om.MFnUintArrayData()
print(d.type() == om.MFn.kUintArrayData, d.length(), len(d))
o = d.create(om.MUintArray([3, 4294967295]))
print(o.hasFn(om.MFn.kUintArrayData), d.length(), d[1], d.array()[0])
out = om.MUintArray()
print(d.copyTo(out).statusCode(), list(out))
print(d.set(9, 0).statusCode(), d[0])
print(d.set(om.MUintArray([1, 2])).statusCode(), list(d.array()))
print(d.set(1, 9).statusCode() != 0)
bad = om.MStatus(om.MStatus.kSuccess)
print(d.length(bad), bad.statusCode())
d[0] = 42
print(d[0], list(d.array()))
o2 = d.create()
print(o2.hasFn(om.MFn.kUintArrayData), d.length())
d2 = om.MFnUintArrayData(o2)
print(d2.length(), d2.type() == om.MFn.kUintArrayData)
print(om.MFnUintArrayData.className())
"#,
        &[
            "False 0 0",
            "True 2 4294967295 3",
            "0 [3, 4294967295]",
            "0 9",
            "0 [1, 2]",
            "True",
            "2 0",
            "42 [42, 2]",
            "True 0",
            "0 True",
            "MFnUintArrayData",
        ],
    );
}
