//! The host work pool: task order, its root task and release.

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
fn python_api_mthreadpool() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
events = []
def region(data, root):
    om.MThreadPool.createTask(lambda d: events.append("a" + d), "1", root)
    om.MThreadPool.createTask(lambda d: events.append("b" + d), "2", root)
print(om.MThreadPool.init() is None, om.MThreadPool.className())
print(om.MThreadPool.newParallelRegion(region, "") is None, events)
events[:] = []
try:
    om.MThreadPool.createTask(lambda d: None, 0, object())
except RuntimeError as e:
    print("root" in str(e))
try:
    om.MThreadPool.newParallelRegion(3, None)
except RuntimeError as e:
    print("callable" in str(e))
print(om.MThreadPool.release() is None)
"#,
        &["True MThreadPool","True ['a1', 'b2']","True","True","True"],
    );
}
