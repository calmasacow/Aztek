//! The Python API 1.0 MFnLayeredShader: creating the material, its per-layer colour, transparency and glow, the
//! compositing flag and the hardware colours.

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
fn python_api_mfnlayeredshader() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnLayeredShader()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(name.startswith("layeredShader"), om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kLayeredShader)
print(fn.compositingFlag(), round(fn.color().r, 4), round(fn.transparency().g, 4), round(fn.glowColor().b, 4))
print(round(fn.hardwareColor().r, 4), round(fn.hardwareShader().r, 4), cmds.attributeQuery("hardwareColor", node=name, exists=True), cmds.attributeQuery("hardwareShader", node=name, exists=True))
print(fn.setCompositingFlag(1) is None, fn.compositingFlag(), cmds.getAttr(name + ".compositingFlag"))
print(fn.setColor(om.MColor(1, 0.5, 0.25)) is None, round(fn.color().r, 4), round(fn.color().g, 4), round(fn.color().b, 4))
print(round(fn.color(1).r, 4), fn.setColor(om.MColor(0.1, 0.2, 0.3), 1) is None, round(fn.color(1).b, 4))
print(fn.setTransparency(om.MColor(0, 0.25, 0.5), 0) is None, round(fn.transparency().g, 4), round(cmds.getAttr(name + ".inputs[0].transparency")[0][2], 4))
print(fn.setTransparency(om.MColor(0.5, 0.5, 0.5), 1) is None, round(fn.transparency(1).r, 4))
print(fn.setGlowColor(om.MColor(0.2, 0.4, 0.6), 0) is None, round(fn.glowColor().b, 4))
print(fn.setGlowColor(om.MColor(0.7, 0.8, 0.9), 1) is None, round(fn.glowColor(1).g, 4))
print(fn.setHardwareColor(om.MColor(0.3, 0.4, 0.5)) is None, round(fn.hardwareColor().g, 4), round(cmds.getAttr(name + ".hardwareColor")[0][2], 4))
print(fn.setHardwareShader(om.MColor(0.6, 0.7, 0.8)) is None, round(fn.hardwareShader().b, 4))
sel = om.MSelectionList(); sel.add(name); so = om.MObject(); sel.getDependNode(0, so)
pf = om.MFnLayeredShader(so)
print(pf.type() == om.MFn.kLayeredShader, pf.compositingFlag(), round(pf.color().b, 4))
cmds.polyCube(n="cube")
cs = om.MSelectionList(); cs.add("cube"); co = om.MObject(); cs.getDependNode(0, co)
try:
    om.MFnLayeredShader(co)
    print("no failure")
except RuntimeError:
    print("not a shader")
print(om.MFnLayeredShader().create(False) is not None)
"#,
        &[
            "True layeredShader True",
            "0 0.0 0.0 0.0",
            "0.0 0.0 True True",
            "True 1 1",
            "True 1.0 0.5 0.25",
            "0.0 True 0.3",
            "True 0.25 0.5",
            "True 0.5",
            "True 0.6",
            "True 0.8",
            "True 0.4 0.5",
            "True 0.8",
            "True 1 0.25",
            "not a shader",
            "True",
        ],
    );
}
