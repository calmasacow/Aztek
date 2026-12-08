//! The Python API 1.0 camera set: its created node and the camera layers it holds.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn camera_set_members() {
    fresh();
    expect(
        r#"
print(om.MFnCameraSet.className() == "MFnCameraSet")
fn = om.MFnCameraSet(); print(fn.type() == om.MFn.kCameraSet)
obj = fn.create("shots"); print(obj.isNull() == False, fn.name() == "shots", fn.getNumLayers())
c1 = cmds.camera(n="camA")[0]; c2 = cmds.camera(n="camB")[0]
def dpath(name):
    s = om.MSelectionList(); s.add(name); d = om.MDagPath(); s.getDagPath(0, d); return d
def dobj(name):
    s = om.MSelectionList(); s.add(name); o = om.MObject(); s.getDependNode(0, o); return o
print(fn.appendLayer(dpath(c1)) is None, fn.getNumLayers())
print(fn.appendLayer(dpath(c2), dobj(c1)) is None, fn.getNumLayers())
d = om.MDagPath(); print(fn.getLayerCamera(1, d) is None, d.fullPathName())
s = om.MObject(); print(fn.getLayerSceneData(1, s) is None, s.isNull() == False)
print(fn.isLayerActive(0), fn.setLayerActive(0, False) is None, fn.isLayerActive(0))
o = om.MScriptUtil(); o.createFromInt(-1); print(fn.setLayerOrder(1, 4) is None, fn.getLayerOrder(1, o.asIntPtr()) is None, om.MScriptUtil.getInt(o.asIntPtr()))
ids = om.MUintArray(); print(fn.getSortedIndices(ids) is None, list(ids))
b = om.MScriptUtil(); b.createFromInt(0); print(fn.setLayerClearDepthValue(0, False) is None, fn.getLayerClearDepthValue(0, b.asBoolPtr()) is None, bool(om.MScriptUtil.getBool(b.asBoolPtr())))
print(fn.setLayerCamera(0, dpath(c2)) is None, fn.setLayerSceneData(0, dobj(c2)) is None)
print(fn.insertLayer(0, dpath(c1)) is None, fn.getNumLayers())
print(fn.deleteLayer(0) is None, fn.getNumLayers())
print(fn.clear() is None, fn.getNumLayers())
dl = om.MDagPathArray(); dl.append(dpath(c1)); dl.append(dpath(c2))
fn2 = om.MFnCameraSet(); made = fn2.create(dl); print(made.isNull() == False, fn2.getNumLayers())
print(fn2.getLayerCamera(0, d) is None, d.fullPathName())
try:
    fn.deleteLayer(9)
    print("no failure")
except RuntimeError as exc:
    print(str(exc).startswith("(kInvalidParameter)"))
"#,
        &[
            "True",
            "True",
            "True True 0",
            "True 1",
            "True 2",
            "True |camB",
            "True True",
            "True True False",
            "True True 4",
            "True [1, 0]",
            "True True False",
            "True True",
            "True 3",
            "True 2",
            "True 0",
            "True 2",
            "True |camA",
            "True",
        ],
    );
}

#[test]
fn python_api_mfncameraset() {
    aztek_init();
    camera_set_members();
}
