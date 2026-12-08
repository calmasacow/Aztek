//! The Python API 1.0 MItInstancer: the documented walk, empty because the host has no instancers.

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
fn python_api_mitinstancer() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

it = om.MItInstancer()
print(it.className())
print(it.isDone(), it.reset() is None, it.next() is None, it.nextParticle() is None, it.nextInstancer() is None, it.isDone())
print(it.instancer().isNull(), it.instancerPath().isValid(), it.path().isValid())
m = it.matrix()
print([m[r][c] for r in range(4) for c in range(4)])
print(it.instancerId(), it.particleId(), it.pathId())
"#,
        &[
            "MItInstancer",
            "True True True True True True",
            "True False False",
            "[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "0 0 0",
        ],
    );
}
