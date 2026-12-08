//! The Python API 1.0 MComputation: the progress range and value, the status text and the interrupt query.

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
fn python_api_mcomputation() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

c = om.MComputation()
print(c.className(), c.progressMin(), c.progressMax(), c.progress(), c.isInterruptRequested())
print(c.beginComputation() is None, c.progressMin(), c.progressMax())
print(c.setProgressRange(10, 20) is None, c.progressMin(), c.progressMax())
print(c.setProgress(5) is None, c.progress())
print(c.setProgress(15) is None, c.progress())
print(c.setProgress(99) is None, c.progress())
print(c.setProgressStatus("working") is None)
print(c.endComputation() is None, c.isInterruptRequested())
print(c.beginComputation(True) is None, c.isInterruptRequested())
print(c.setProgress(11) is None, c.progress())
print(c.endComputation() is None)
try:
    c.setProgressRange(9, 1)
    print("accepted")
except RuntimeError:
    print("bad range")
"#,
        &[
            "MComputation 0 100 0 False",
            "True 0 100",
            "True 10 20",
            "True 10",
            "True 15",
            "True 20",
            "True",
            "True False",
            "True False",
            "True 11",
            "True",
            "bad range",
        ],
    );
}
