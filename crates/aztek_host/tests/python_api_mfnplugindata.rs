//! The Python API 1.0 MFnPluginData: the const data view of a plug-in's own data.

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
fn python_api_mfnplugindata() {
    let dir = std::env::temp_dir().join(format!("aztek_om1_plugindata_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("blobDataV1.py"),
        r#"
import maya.OpenMaya as OpenMaya
import maya.OpenMayaMPx as OpenMayaMPx

kId = OpenMaya.MTypeId(0x8700B)


class Blob(OpenMayaMPx.MPxData):
    def __init__(self):
        OpenMayaMPx.MPxData.__init__(self)

    def typeId(self):
        return kId

    def name(self):
        return "blob"

    def copy(self, src):
        return None

    def writeASCII(self):
        return "blob"


def creator():
    return OpenMayaMPx.asMPxPtr(Blob())


def initializePlugin(mobject):
    OpenMayaMPx.MFnPlugin(mobject).registerData("blobData", kId, creator)


def uninitializePlugin(mobject):
    OpenMayaMPx.MFnPlugin(mobject).deregisterData(kId)
"#,
    )
    .unwrap();
    let dirs = dir.to_str().unwrap().replace('\\', "/");
    aztek_init();
    expect(
        &format!(
            r#"
import os
import maya.cmds as cmds
import maya.OpenMaya as om
os.environ["AZTEK_PLUG_IN_PATH"] = "{dirs}"
print(cmds.loadPlugin("blobDataV1"))
fn = om.MFnPluginData()
fn.create(om.MTypeId(0x8700B))
data = fn.data()
const = fn.constData()
print(type(data).__name__, data is const, const.name(), const.typeId() == om.MTypeId(0x8700B))
print(fn.constData() is fn.data(), fn.typeId() == om.MTypeId(0x8700B))
print(cmds.unloadPlugin("blobDataV1"))
"#
        ),
        &[
            "['blobDataV1']",
            "Blob True blob True",
            "True True",
            "['blobDataV1']",
        ],
    );
}
