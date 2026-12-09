//! The Python API 1.0 MPxMaterialInformation: the material node, its kind and the plug-in hooks.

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
fn python_api_mpxmaterialinformation() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

cmds.newScene()
cmds.shadingNode("lambert", asShader=True, n="probeMaterial")
sel = om.MSelectionList()
sel.add("probeMaterial")
mat = om.MObject()
sel.getDependNode(0, mat)

info = mpx.MPxMaterialInformation(mat)
print(info.fMaterialNode.isNull(), info.fMaterialType, info.useMaterialAsTexture())
info.fMaterialType = mpx.MPxMaterialInformation.kTexture
print(info.useMaterialAsTexture())
empty = mpx.MPxMaterialInformation()
print(empty.fMaterialNode.isNull(), empty.useMaterialAsTexture())
print(mpx.MPxMaterialInformation.kSimpleMaterial, mpx.MPxMaterialInformation.kOverrideDraw)
plug = om.MFnDependencyNode(mat).findPlug("color", False)
for call in (info.materialInfoIsDirty, info.connectAsTexture, info.textureDisconnected, info.computeMaterial):
    try:
        call(plug)
        print("no raise")
    except RuntimeError:
        print("raised")
print(mpx.MPxMaterialInformation.className())
"#,
        &[
            "False 0 False",
            "True",
            "True False",
            "0 2",
            "raised",
            "raised",
            "raised",
            "raised",
            "MPxMaterialInformation",
        ],
    );
}
