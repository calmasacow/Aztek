//! The poly tweak UV command base: syntax, parsing and the documented failure.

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
fn python_api_mpxpolytweakuvcommand() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
c = mpx.MPxPolyTweakUVCommand()
print(isinstance(c.newSyntax(), om.MSyntax))
print(c.setCommandString("polyTweakUV") is None, str(c.commandString()))
try:
    c.parseSyntax(None)
except RuntimeError as e:
    print("MArgDatabase" in str(e))
uv = om.MIntArray()
us = om.MFloatArray()
vs = om.MFloatArray()
try:
    c.getTweakedUVs(om.MObject(), uv, us, vs)
except RuntimeError as e:
    print("subclass" in str(e))
class C(mpx.MPxPolyTweakUVCommand):
    def getTweakedUVs(self, mesh, uvList, uPos, vPos):
        uvList.append(4)
        uPos.append(0.25)
        vPos.append(0.75)
d = C()
print(d.getTweakedUVs(om.MObject(), uv, us, vs) is None, uv[0], us[0], vs[0])
"#,
        &["True","True polyTweakUV","True","True","True 4 0.25 0.75"],
    );
}
