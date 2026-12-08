//! maya.OpenMaya.MFnDirectionalLight: creating a directional light, its shadow angle and its position-based
//! lighting flag, on real light nodes.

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
fn python_api_mfndirectionallight() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
print(om.MFnDirectionalLight.className())
fn = om.MFnDirectionalLight()
obj = fn.create()
name = fn.name()
print(fn.type() == om.MFn.kDirectionalLight, obj.apiType() == om.MFn.kDirectionalLight)
print(round(fn.shadowAngle(), 6), fn.useLightPosition())
print(fn.setShadowAngle(35.5) == om.MStatus.kSuccess, round(fn.shadowAngle(), 6))
print(fn.setUseLightPosition(True) == om.MStatus.kSuccess, fn.useLightPosition())
print(round(cmds.getAttr(name + ".lightAngle"), 6), cmds.getAttr(name + ".useLightPosition"))
"#,
        &[
            "MFnDirectionalLight",
            "True True",
            "0.0 False",
            "True 35.5",
            "True True",
            "35.5 True",
        ],
    );
    expect(
        r#"
sel = om.MSelectionList(); sel.add(name)
dp = om.MDagPath(); sel.getDagPath(0, dp)
fn2 = om.MFnDirectionalLight(dp)
print(fn2.name().startswith("directionalLight"), round(fn2.shadowAngle(), 3), fn2.useLightPosition())
node = dp.node()
fn3 = om.MFnDirectionalLight(node)
print(fn3.shadowAngle() == fn2.shadowAngle())
cmds.polyCube(n="parent")
psel = om.MSelectionList(); psel.add("parent")
p = om.MObject(); psel.getDependNode(0, p)
fn4 = om.MFnDirectionalLight()
made = fn4.create(p, False, True)
print(made.apiType() == om.MFn.kDirectionalLight, fn4.type() == om.MFn.kDirectionalLight)
try:
    om.MFnDirectionalLight(om.MObject())
    print("null accepted")
except RuntimeError:
    print("null refused")
try:
    om.MFnDirectionalLight(om.MObject())
except RuntimeError as e:
    print("incompatible", "incompatible" in str(e))
"#,
        &[
            "True 35.5 True",
            "True",
            "True True",
            "null refused",
            "incompatible True",
        ],
    );
}
