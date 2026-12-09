//! The 1.0 polygon triangulation node's function registry.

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
fn python_api_mpxpolytrg() {
    aztek_init();
    expect(
        r#"
import maya.OpenMayaMPx as mpx
n = mpx.MPxPolyTrg()
print(n.isAbstractClass(), n.type() == mpx.MPxNode.kDependNode, n.compute(None, None) is None, n.postConstructor() is None)
seen = []
def f(verts, normals, loops, nbLoop, nbTrg, trg):
    seen.append((len(verts), nbLoop, nbTrg))
print(n.registerTrgFunction("cube", f) is None)
try:
    n.registerTrgFunction("cube", f)
    print("no failure")
except RuntimeError as e:
    print("already" in str(e))
try:
    n.registerTrgFunction("bad", 3)
    print("no failure")
except RuntimeError as e:
    print("callable" in str(e))
print(mpx.MPxPolyTrg._trg_functions["cube"] is f)
print(n.unregisterTrgFunction("cube") is None, "cube" in mpx.MPxPolyTrg._trg_functions)
try:
    n.unregisterTrgFunction("cube")
except RuntimeError as e:
    print("registered" in str(e))
"#,
        &["False True True True","True","True","True","True","True False","True"],
    );
}
