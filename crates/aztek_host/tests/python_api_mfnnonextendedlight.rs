//! The Python API 1.0 non-extended light function set: shadow radius, soft shadows and depth-map settings.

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
fn python_api_mfnnonextendedlight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
name = cmds.createNode("pointLight")
sel = om.MSelectionList(); sel.add(name)
obj = om.MObject(); sel.getDependNode(0, obj)
fn = om.MFnNonExtendedLight(obj)
print(fn.type() == om.MFn.kLight, fn.className())
print(round(fn.shadowRadius(), 3), fn.castSoftShadows(), fn.useDepthMapShadows())
print(fn.depthMapFilterSize(), fn.depthMapResolution(), round(fn.depthMapBias(), 4))
print(fn.useDepthMapAutoFocus(), round(fn.depthMapWidthFocus(), 1), round(fn.depthMapFocus(), 1))
fn.setShadowRadius(1.75); print(cmds.getAttr(name + ".shadowRadius"))
fn.setCastSoftShadows(True); print(cmds.getAttr(name + ".castSoftShadows"))
fn.setUseDepthMapShadows(True); print(cmds.getAttr(name + ".useDepthMapShadows"))
fn.setDepthMapFilterSize(3); print(cmds.getAttr(name + ".dmapFilterSize"))
fn.setDepthMapResolution(1024); print(cmds.getAttr(name + ".dmapResolution"))
fn.setDepthMapBias(0.02); print(round(cmds.getAttr(name + ".dmapBias"), 3))
fn.setUseDepthMapAutoFocus(False); print(cmds.getAttr(name + ".useDmapAutoFocus"))
fn.setDepthMapWidthFocus(12.5); print(cmds.getAttr(name + ".dmapWidthFocus"))
fn.setDepthMapFocus(3.25); print(cmds.getAttr(name + ".dmapFocus"))
print(round(fn.shadowRadius(), 3), fn.castSoftShadows(), fn.useDepthMapShadows(), fn.depthMapFilterSize())
print(fn.depthMapResolution(), round(fn.depthMapBias(), 3), fn.useDepthMapAutoFocus())
print(round(fn.depthMapWidthFocus(), 2), round(fn.depthMapFocus(), 2))
spot = cmds.createNode("spotLight")
sel.add(spot); obj2 = om.MObject(); sel.getDependNode(1, obj2)
print(om.MFnNonExtendedLight(om.MDagPath.getAPathTo(obj2)).object().apiType() == om.MFn.kSpotLight)
amb = cmds.createNode("ambientLight")
sel.add(amb); obj3 = om.MObject(); sel.getDependNode(2, obj3)
try:
    om.MFnNonExtendedLight(obj3)
    print("accepted")
except RuntimeError:
    print("rejected")
"#,
        &[
            "True MFnNonExtendedLight",
            "0.0 False False",
            "1 512 0.001",
            "True 100.0 90.0",
            "1.75",
            "True",
            "True",
            "3",
            "1024",
            "0.02",
            "False",
            "12.5",
            "3.25",
            "1.75 True True 3",
            "1024 0.02 False",
            "12.5 3.25",
            "True",
            "rejected",
        ],
    );
}
