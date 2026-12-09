//! The Python API 1.0 MArgList: get fills a number pointer, a string, a vector, a matrix and arrays.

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
fn python_api_marglist() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
a = om.MArgList([True, 5, 2.5, "hello", [1, 2, 3], 90.0, 4.0])
u = om.MScriptUtil(); u.createFromInt(0); bp = u.asBoolPtr(); print(a.get(0, bp) is None, om.MScriptUtil.getBool(bp))
u.createFromInt(0); ip = u.asIntPtr(); a.get(1, ip); print(om.MScriptUtil.getInt(ip))
u.createFromDouble(0.0); dp = u.asDoublePtr(); a.get(2, dp); print(om.MScriptUtil.getDouble(dp))
text = om.MString(); a.get(3, text); print(str(text))
ints = om.MIntArray(); a.get(4, ints); print(list(ints))
v = om.MVector(); a.get(4, v); print(v.x, v.y, v.z)
m = om.MMatrix(); b = om.MArgList([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 3, 4, 5, 1]); b.get(0, m)
print(m(3, 0), m(3, 1), m(3, 2))
ang = om.MAngle(); a.get(5, ang); print(ang.value())
dist = om.MDistance(); a.get(6, dist); print(dist.value())
time = om.MTime(); a.get(1, time); print(time.value)
"#,
        &[
            "True True",
            "5",
            "2.5",
            "hello",
            "[1, 2, 3]",
            "1.0 2.0 3.0",
            "3.0 4.0 5.0",
            "90.0",
            "4.0",
            "5.0",
        ],
    );
}
