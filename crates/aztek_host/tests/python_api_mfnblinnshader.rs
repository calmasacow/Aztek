//! The Python API 1.0 MFnBlinnShader: creating a blinn material, its highlight channels and the type check.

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
fn python_api_mfnblinnshader() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

fn = om.MFnBlinnShader()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(fn.className(), name.startswith("blinn"), om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kBlinn)
print(round(fn.eccentricity(), 4), round(fn.specularRollOff(), 4))
print(fn.setEccentricity(0.5) is None, round(fn.eccentricity(), 4), round(cmds.getAttr(name + ".eccentricity"), 4))
print(fn.setSpecularRollOff(0.4) is None, round(fn.specularRollOff(), 4), round(cmds.getAttr(name + ".specularRollOff"), 4))
print(round(fn.color().r, 4), fn.setColor(om.MColor(1, 0.5, 0.25)) is None, round(fn.color().g, 4))
print(om.MFnBlinnShader().create(False) is not None)

cmds.shadingNode("phong", asShader=True, name="ph")
sel = om.MSelectionList(); sel.add("ph"); po = om.MObject(); sel.getDependNode(0, po)
try:
    om.MFnBlinnShader(po)
    print("accepted")
except RuntimeError:
    print("not a blinn")
"#,
        &[
            "MFnBlinnShader True blinn True",
            "0.3 0.7",
            "True 0.5 0.5",
            "True 0.4 0.4",
            "0.5 True 0.5",
            "True",
            "not a blinn",
        ],
    );
}
