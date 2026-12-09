//! The non-ambient light function set: its decay rate and type.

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
fn python_api_mfnnonambientlight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.pointLight(n="lamp")
sel = om.MSelectionList()
sel.add("lamp")
dp = om.MDagPath()
sel.getDagPath(0, dp)
dp.extendToShape()
f = om.MFnNonAmbientLight(dp)
print(f.className(), f.type() == om.MFn.kNonAmbientLight)
print(f.decayRate(), f.setDecayRate(2) is None, f.decayRate())
fb = om.MFnNonAmbientLight()
print(fb.setObject(dp) is fb, fb.decayRate())
cmds.ambientLight(n="amb")
sel2 = om.MSelectionList()
sel2.add("amb")
dp2 = om.MDagPath()
sel2.getDagPath(0, dp2)
dp2.extendToShape()
try:
    om.MFnNonAmbientLight(dp2)
except RuntimeError as e:
    print("ambient" in str(e))
"#,
        &["MFnNonAmbientLight True","0 True 2","True 2","True"],
    );
}
