//! The Python API 1.0 MAtomic: the pre and post increments and decrements, the amounts, set and compare-and-swap over
//! a caller's integer pointer.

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
fn python_api_matomic() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

u = om.MScriptUtil(); u.createFromInt(10); p = u.asIntPtr()
print(om.MAtomic.preIncrement(p), om.MScriptUtil.getInt(p))
print(om.MAtomic.postIncrement(p), om.MScriptUtil.getInt(p))
print(om.MAtomic.increment(p, 5), om.MScriptUtil.getInt(p))
print(om.MAtomic.preDecrement(p), om.MScriptUtil.getInt(p))
print(om.MAtomic.postDecrement(p), om.MScriptUtil.getInt(p))
print(om.MAtomic.decrement(p, 3), om.MScriptUtil.getInt(p))
print(om.MAtomic.set(p, 42), om.MScriptUtil.getInt(p))
print(om.MAtomic.compareAndSwap(p, 7, 100), om.MScriptUtil.getInt(p))
print(om.MAtomic.compareAndSwap(p, 42, 100), om.MScriptUtil.getInt(p))
print(all(callable(getattr(om.MAtomic, n)) for n in ["preIncrement", "postIncrement", "increment", "preDecrement", "postDecrement", "decrement", "set", "compareAndSwap"]))
print("COUNT", len([n for n in dir(om.MAtomic) if not n.startswith("_")]))
"#,
        &[
            "11 11",
            "11 12",
            "17 17",
            "16 16",
            "16 15",
            "12 12",
            "42 42",
            "42 42",
            "42 100",
            "True",
            "COUNT 8",
        ],
    );
}
