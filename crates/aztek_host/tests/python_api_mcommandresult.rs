//! The Python API 1.0 MCommandResult: the result kinds, including the 64-bit int forms, and the typed reads.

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
fn python_api_mcommandresult() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

r = om.MCommandResult()
print(r.kInvalid, r.kInt, r.kInt64, r.kIntArray, r.kInt64Array)
print(r.kDouble, r.kDoubleArray, r.kString, r.kStringArray, r.kVector, r.kVectorArray, r.kMatrix, r.kMatrixArray)
print(r.resultType() == om.MCommandResult.kInvalid)
cmds.newScene()
cmds.polySphere(n="ball")
out = om.MCommandResult()
om.MGlobal.executeCommand("ls -type transform", out)
print(out.resultType() == om.MCommandResult.kStringArray)
sa = om.MStringArray()
out.getResult(sa)
print(sa.length() >= 1, "ball" in [str(x) for x in sa])
print(r.kInt64 == 2, r.kInt64Array == 4, om.MCommandResult.kIntArray == 3)
print("COUNT", len([n for n in dir(om.MCommandResult) if not n.startswith("_")]))
"#,
        &[
            "0 1 2 3 4",
            "5 6 7 8 9 10 11 12",
            "True",
            "True",
            "True True",
            "True True True",
            "COUNT 17",
        ],
    );
}
