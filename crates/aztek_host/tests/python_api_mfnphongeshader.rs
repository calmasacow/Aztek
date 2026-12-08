//! The Python API 1.0 phong E shader function set: its roughness, highlight size and highlight colour.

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
fn python_api_mfnphongeshader() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnPhongEShader()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kPhongExplorer, fn.className(), name.startswith("phongE"))
print(round(fn.roughness(), 4), round(fn.highlightSize(), 4), round(fn.whiteness().r, 4), round(fn.whiteness().g, 4), round(fn.whiteness().b, 4))
print(fn.setRoughness(0.75) is None, round(fn.roughness(), 4))
print(fn.setHighlightSize(0.25) is None, round(fn.highlightSize(), 4))
print(fn.setWhiteness(om.MColor(0.1, 0.2, 0.3)) is None, round(fn.whiteness().r, 4), round(fn.whiteness().b, 4))
print(round(cmds.getAttr(name + ".roughness"), 4), round(cmds.getAttr(name + ".highlightSize"), 4))
sel = om.MSelectionList(); sel.add(name); made = om.MObject(); sel.getDependNode(0, made)
fn2 = om.MFnPhongEShader(made)
print(fn2.object() == obj, round(fn2.roughness(), 4))
print(om.MFnPhongEShader().create(False) is not None)
cmds.shadingNode("lambert", asShader=True, name="lam")
sel.add("lam"); lam = om.MObject(); sel.getDependNode(1, lam)
try:
    om.MFnPhongEShader(lam)
    print("no failure")
except RuntimeError:
    print("not phong E")
try:
    om.MFnPhongEShader(om.MObject())
    print("no failure")
except RuntimeError:
    print("null object")
"#,
        &[
            "phongE True MFnPhongEShader True",
            "0.5 0.5 0.5 0.5 0.5",
            "True 0.75",
            "True 0.25",
            "True 0.1 0.3",
            "0.75 0.25",
            "True 0.75",
            "True",
            "not phong E",
            "null object",
        ],
    );
}
