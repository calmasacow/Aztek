//! The Python API 1.0 MFnAreaLight: creating an area light and reading it back.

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
fn python_api_mfnarealight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
fn = om.MFnAreaLight()
sh = fn.create()
print(sh.isNull(), fn.type() == om.MFn.kAreaLight, fn.name())
print(om.MFnDependencyNode(sh).typeName(), cmds.objectType(fn.name()))
print(fn.object().isNull(), fn.name())

parent = cmds.createNode("transform", n="areaParent")
sel = om.MSelectionList()
sel.add(parent)
pobj = om.MObject()
sel.getDependNode(0, pobj)
made = fn.create(pobj, True, True)
print(made.isNull(), cmds.listRelatives("areaParent", children=True) is not None)
print(fn.name().startswith("areaLight"), not fn.parent(0).isNull())
print(om.MFnAreaLight.className())
"#,
        &[
            "False True areaLightShape1",
            "areaLight areaLight",
            "False areaLightShape1",
            "False True",
            "True True",
            "MFnAreaLight",
        ],
    );
}
