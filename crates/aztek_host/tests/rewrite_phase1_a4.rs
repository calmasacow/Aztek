//! Phase 1, agent A4: the class names, the node cache hooks and the do-not-write state of the 1.0 classes.
//!
//! The member audit is only the start; each class also gets a behavior check for the members added here.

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

fn mpxnode_cache_and_write_state() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

n = mpx.MPxNode()
print(mpx.MPxNode.className(), n.className())
print(n.doNotWrite())
print(n.setDoNotWrite(True) is None, n.doNotWrite())
status = om.MStatus()
print(n.doNotWrite(status), status.statusCode())
print(n.setDoNotWrite(False) is None, n.doNotWrite())
print(type(n.forceCache()).__name__)
print(n.setMPSafe(True) is None, n._mp_safe)
print(isinstance(n._forceCache(om.MDGContext()), om.MDataBlock))

# The state belongs to the instance, so a second node is unaffected.
a = mpx.MPxNode()
b = mpx.MPxNode()
a.setDoNotWrite(True)
print(a.doNotWrite(), b.doNotWrite())
print(a.setMPSafe(True) is None, b._mp_safe)
"#,
        &[
            "MPxNode MPxNode",
            "False",
            "True True",
            "True 0",
            "True False",
            "MDataBlock",
            "True True",
            "True",
            "True False",
            "True False",
        ],
    );
}

#[test]
fn rewrite_phase1_a4() {
    aztek_init();
    mpxnode_cache_and_write_state();
}
