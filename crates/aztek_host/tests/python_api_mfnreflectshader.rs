//! The Python API 1.0 reflective shader function set: its specular colour, reflectivity and reflection map.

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

fn node(name: &str) -> String {
    format!(
        r#"
sel = om.MSelectionList(); sel.add("{name}"); {name}_obj = om.MObject(); sel.getDependNode(0, {name}_obj)
"#
    )
    .replace("{name}", name)
}

#[test]
fn python_api_mfnreflectshader() {
    aztek_init();
    expect(
        &format!(
            r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.shadingNode("blinn", asShader=True, name="refl"){refl}
fn = om.MFnReflectShader(refl_obj)
print(fn.type() == om.MFn.kReflect, fn.className(), om.MFnDependencyNode(refl_obj).typeName())
print(round(fn.specularColor().r, 4), round(fn.specularColor().g, 4), round(fn.reflectivity(), 4), round(fn.reflectedColor().r, 4), fn.reflectedRayDepthLimit())
print(fn.setSpecularColor(om.MColor(0.1, 0.2, 0.3)) is None, round(fn.specularColor().r, 4), round(fn.specularColor().g, 4))
print(round(cmds.getAttr("refl.specularColor")[0][1], 4))
print(fn.setReflectivity(0.25) is None, round(fn.reflectivity(), 4))
print(fn.setReflectedColor(om.MColor(0.4, 0.5, 0.6)) is None, round(fn.reflectedColor().b, 4))
print(fn.setReflectedRayDepthLimit(4) is None, fn.reflectedRayDepthLimit())
print(round(fn.color().r, 4), fn.setColor(om.MColor(0.7, 0.6, 0.5)) is None, round(fn.color().g, 4))
cmds.shadingNode("phong", asShader=True, name="ph"){ph}
pf = om.MFnReflectShader(ph_obj)
print(pf.type() == om.MFn.kReflect, round(pf.reflectivity(), 4), pf.setReflectivity(0.75) is None, round(pf.reflectivity(), 4))
cmds.shadingNode("lambert", asShader=True, name="lam"){lam}
try:
    om.MFnReflectShader(lam_obj)
    print("no failure")
except RuntimeError:
    print("not reflective")
try:
    om.MFnReflectShader(om.MObject())
    print("no failure")
except RuntimeError:
    print("null object")
"#,
            refl = node("refl"),
            ph = node("ph"),
            lam = node("lam"),
        ),
        &[
            "True MFnReflectShader blinn",
            "0.5 0.5 0.5 0.0 1",
            "True 0.1 0.2",
            "0.2",
            "True 0.25",
            "True 0.6",
            "True 4",
            "0.5 True 0.6",
            "True 0.5 True 0.75",
            "not reflective",
            "null object",
        ],
    );
}
