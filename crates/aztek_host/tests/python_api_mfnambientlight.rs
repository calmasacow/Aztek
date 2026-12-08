//! The Python API 1.0 MFnAmbientLight: creating an ambient light, its shade and soft-shadow settings, and the type check.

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
fn python_api_mfnambientlight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

fn = om.MFnAmbientLight()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(fn.className(), name.startswith("ambientLight"), om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kAmbientLight)
print(round(fn.ambientShade(), 4), fn.castSoftShadows(), round(fn.shadowRadius(), 4))
print(fn.setAmbientShade(0.25) is None, round(fn.ambientShade(), 4), round(cmds.getAttr(name + ".ambientShade"), 4))
print(fn.setCastSoftShadows(True) is None, fn.castSoftShadows(), cmds.getAttr(name + ".castSoftShadows"))
print(fn.setShadowRadius(1.75) is None, round(fn.shadowRadius(), 4), round(cmds.getAttr(name + ".shadowRadius"), 4))

cmds.group(em=True, n="grp")
parent = om.MSelectionList(); parent.add("grp"); pobj = om.MObject(); parent.getDependNode(0, pobj)
child = fn.create(pobj, True, True)
print(om.MFnDependencyNode(child).typeName(), len(cmds.listRelatives("grp", children=True)) > 0)

cmds.ambientLight(n="amb")
sel = om.MSelectionList(); sel.add("amb"); aobj = om.MObject(); sel.getDependNode(0, aobj)
if aobj.apiType() != om.MFn.kAmbientLight:
    shape = cmds.listRelatives("amb", shapes=True)[0]
    sel = om.MSelectionList(); sel.add(shape); sel.getDependNode(0, aobj)
afn = om.MFnAmbientLight(aobj)
print(round(afn.ambientShade(), 4), afn.setAmbientShade(0.6) is None, round(afn.ambientShade(), 4))

cmds.polyCube(n="box")
bsel = om.MSelectionList(); bsel.add("box"); bobj = om.MObject(); bsel.getDependNode(0, bobj)
try:
    om.MFnAmbientLight(bobj)
    print("accepted")
except RuntimeError:
    print("not a light")
"#,
        &[
            "MFnAmbientLight True ambientLight True",
            "0.45 False 0.0",
            "True 0.25 0.25",
            "True True True",
            "True 1.75 1.75",
            "ambientLight True",
            "0.45 True 0.6",
            "not a light",
        ],
    );
}
