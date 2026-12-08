//! maya.OpenMaya.MTimer: the begin and end marks, the elapsed span and the copied meter.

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
fn python_api_mtimer() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
t = om.MTimer()
print(t.elapsedTime())
t.beginTimer()
n = 0
for i in range(20000):
    n += i
t.endTimer()
d = t.elapsedTime()
print(d >= 0.0, d < 10.0, n)
t.clear()
print(t.elapsedTime())
t.beginTimer()
t.endTimer()
copy = om.MTimer(t)
print(copy == t, copy != om.MTimer(), copy.elapsedTime() == t.elapsedTime(), t.elapsedTime() >= 0.0)
"#,
        &["0.0", "True True 199990000", "0.0", "True True True True"],
    );
}
