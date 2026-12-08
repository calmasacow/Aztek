//! The Python API 1.0 MFnLambertShader: creating a material, reading and writing its channels, and the type check.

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
fn python_api_mfnlambertshader() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnLambertShader()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(name.startswith("lambert"), om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kLambert)
print(round(fn.color().r, 4), round(fn.color().g, 4), round(fn.color().b, 4), round(fn.transparency().r, 4))
print(round(fn.ambientColor().r, 4), round(fn.incandescence().r, 4), round(fn.diffuseCoeff(), 4), round(fn.translucenceCoeff(), 4))
print(round(fn.glowIntensity(), 4), fn.hideSource(), fn.refractedRayDepthLimit(), round(fn.refractiveIndex(), 4), fn.rtRefractedColor())
print(fn.setColor(om.MColor(1, 0.5, 0.25)) is None, round(fn.color().r, 4), round(fn.color().g, 4), round(fn.color().b, 4))
print(fn.setTransparency(om.MColor(0, 0.25, 0.5)) is None, round(cmds.getAttr(name + ".transparency")[0][1], 4))
print(fn.setAmbientColor(om.MColor(0.1, 0.2, 0.3)) is None, round(fn.ambientColor().b, 4))
print(fn.setIncandescence(om.MColor(0.4, 0.5, 0.6)) is None, round(fn.incandescence().g, 4))
print(fn.setDiffuseCoeff(0.25) is None, round(fn.diffuseCoeff(), 4), round(cmds.getAttr(name + ".diffuse"), 4))
print(fn.setTranslucenceCoeff(0.5) is None, round(fn.translucenceCoeff(), 4))
print(fn.setGlowIntensity(0.75) is None, round(fn.glowIntensity(), 4))
print(fn.setHideSource(True) is None, fn.hideSource(), cmds.getAttr(name + ".hideSource"))
print(fn.setRefractedRayDepthLimit(3) is None, fn.refractedRayDepthLimit())
print(fn.setRefractiveIndex(1.5) is None, round(fn.refractiveIndex(), 4))
print(fn.setRtRefractedColor(True) is None, fn.rtRefractedColor())
print(fn.setHideSource(False) is None, fn.hideSource())
ph = cmds.shadingNode("phong", asShader=True, name="ph")
sel = om.MSelectionList(); sel.add("ph"); po = om.MObject(); sel.getDependNode(0, po)
pf = om.MFnLambertShader(po)
print(om.MFnDependencyNode(po).typeName(), pf.type() == om.MFn.kLambert, round(pf.color().r, 4))
cmds.polyCube(n="box")
sel2 = om.MSelectionList(); sel2.add("box"); bo = om.MObject(); sel2.getDependNode(0, bo)
try:
    om.MFnLambertShader(bo)
    print("no failure")
except RuntimeError:
    print("not a shader")
print(om.MFnLambertShader().create(False) is not None)
"#,
        &[
            "True lambert True",
            "0.5 0.5 0.5 0.0",
            "0.0 0.0 0.8 0.0",
            "0.0 False 6 1.0 False",
            "True 1.0 0.5 0.25",
            "True 0.25",
            "True 0.3",
            "True 0.5",
            "True 0.25 0.25",
            "True 0.5",
            "True 0.75",
            "True True True",
            "True 3",
            "True 1.5",
            "True True",
            "True False",
            "phong True 0.5",
            "not a shader",
            "True",
        ],
    );
}
