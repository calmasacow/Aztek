//! The Python API 1.0 MPxMayaAsciiFilter: the read and write methods, the file it was given, and the protected write
//! filters a subclass can narrow.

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
fn python_api_mpxmayaasciifilter() {
    aztek_init();
    expect(
        r#"
import os, tempfile
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

# A path as the reference gives it back on every system: with forward slashes.
path = tempfile.gettempdir().replace("\\", "/") + "/aztek_mpxasciifilter.ma"
cmds.newScene()
cmds.polySphere(n="ball")
f = mpx.MPxMayaAsciiFilter()
fo = om.MFileObject()
fo.setRawFullName(path)
print(f.className(), f.haveReadMethod(), f.haveWriteMethod(), f.file().rawFullName())
print(f.writer(fo, "", mpx.MPxFileTranslator.kSaveAccessMode) is None, os.path.exists(path))
cmds.newScene()
print(cmds.objExists("ball"))
print(f.reader(fo, "", mpx.MPxFileTranslator.kOpenAccessMode) is None, cmds.objExists("ball"))
print(f.file().rawFullName() == path)

n = om.MFnDependencyNode()
obj = om.MSelectionList().add("ball").getDependNode(0)
print(f.writesCreateNode(obj), f.writesSelectNode(obj), f.writesMetadata(), f.writesRequirements())
plug = om.MFnDependencyNode(obj).findPlug("translate", False)
print(f.writesSetAttr(plug), f.writesConnectAttr(plug, plug), f.writesDisconnectAttr(plug, plug))
print(f.writesParentNode(om.MDagPath(), om.MDagPath()), f.processReadOptions("") is None, f.processWriteOptions("") is None)
print(f.writePostHeader(None) is None, f.writePreTrailer(None) is None, f.writePreCreateNodesBlock(None) is None)
print(f.writePostRequires(None) is None, f.writePostCreateNodesBlock(None) is None)
print(f.writePreConnectAttrsBlock(None) is None, f.writePostConnectAttrsBlock(None) is None)
names = ["reader", "writer", "haveReadMethod", "haveWriteMethod", "processReadOptions", "processWriteOptions", "writesRequirements", "writesMetadata", "writesCreateNode", "writesSetAttr", "writesConnectAttr", "writesDisconnectAttr", "writesParentNode", "writesSelectNode", "writesFileReference", "writePostHeader", "writePostRequires", "writePreCreateNodesBlock", "writePostCreateNodesBlock", "writePreConnectAttrsBlock", "writePostConnectAttrsBlock", "writePreTrailer", "file"]
print(all(callable(getattr(mpx.MPxMayaAsciiFilter, x)) for x in names))
print("COUNT", len([x for x in dir(mpx.MPxMayaAsciiFilter) if not x.startswith("_")]))
os.remove(path)
"#,
        &[
            "MPxMayaAsciiFilter True True ",
            "True True",
            "False",
            "True True",
            "True",
            "True True True True",
            "True True True",
            "True True True",
            "True True True",
            "True True",
            "True True",
            "True",
            "COUNT 47",
        ],
    );
}
