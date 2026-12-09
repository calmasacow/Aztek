//! The Python API 1.0 MPxMultiPolyTweakUVCommand: the syntax, pre-process and tweak hooks.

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
fn python_api_mpxmultipolytweakuvcommand() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

c = mpx.MPxMultiPolyTweakUVCommand()
syn = c.newSyntax()
print(type(syn).__name__, syn is not None)
uv = om.MIntArray()
uv[:] = [0, 1, 2]
us = om.MFloatArray()
vs = om.MFloatArray()
mesh = om.MObject()
print(c.parseSyntax(None) is None)
print(c.preProcessUVs(mesh, uv) is None, uv.length())
print(c.getTweakedUVs(mesh, uv, us, vs) is None, us.length(), vs.length())
print(c.isUndoable(), c.hasSyntax())
print(mpx.MPxMultiPolyTweakUVCommand.className())
"#,
        &[
            "MSyntax True",
            "True",
            "True 3",
            "True 0 0",
            "False False",
            "MPxMultiPolyTweakUVCommand",
        ],
    );
}
