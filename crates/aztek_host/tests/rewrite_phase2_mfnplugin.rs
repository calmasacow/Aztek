//! Phase 2 agent B3: `maya.OpenMayaMPx.MFnPlugin` is the from-scratch 1.0 class.
//!
//! The audit walks all 68 reference members and the constants, checks the class is the same object as
//! `maya.OpenMaya.MFnPlugin` with no `aztek.api` base, and then loads a 1.0 plug-in whose `initializePlugin` uses the
//! MPx name: its transform, node, command and data registrations must drive the host, and go again on unload.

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

/// The reference's 68 deduplicated public member names, constructors and the inherited MFnBase calls aside.
const REFERENCE_MEMBERS: &str = "type vendor version apiVersion name loadPath setName setVersion \
registerCommand deregisterCommand registerControlCommand deregisterControlCommand \
registerModelEditorCommand deregisterModelEditorCommand registerConstraintCommand deregisterConstraintCommand \
registerContextCommand deregisterContextCommand registerNode deregisterNode registerEvaluator deregisterEvaluator \
registerTopologyEvaluator deregisterTopologyEvaluator registerShape registerTransform registerData deregisterData \
registerDevice deregisterDevice registerFileTranslator deregisterFileTranslator registerURIFileResolver \
deregisterURIFileResolver registerIkSolver deregisterIkSolver registerCacheFormat deregisterCacheFormat \
registerUIStrings registerUI registerDragAndDropBehavior deregisterDragAndDropBehavior registerImageFile \
deregisterImageFile registerRenderPassImpl deregisterRenderPassImpl registerAttributePatternFactory \
deregisterAttributePatternFactory registerAnimCurveInterpolator deregisterAnimCurveInterpolator registerDisplayFilter \
deregisterDisplayFilter registerRenderer deregisterRenderer matrixTypeIdFromXformId addMenuItem removeMenuItem \
registerMaterialInfo unregisterMaterialInfo registerBakeEngine unregisterBakeEngine setCallableInfo getCallableInfo \
findPlugin isNodeRegistered setRegisteringCallableScript registeringCallableScript className";

fn class_surface() {
    let members = REFERENCE_MEMBERS.split_whitespace().map(|m| format!("\"{m}\"")).collect::<Vec<_>>().join(", ");
    expect(
        &format!(
            r#"
import maya.OpenMayaMPx as mpx
import maya.OpenMaya as om
names = [{members}]
print(len(names), mpx.MFnPlugin is om.MFnPlugin)
print(mpx.MFnPlugin.__module__, mpx.MFnPlugin.__mro__[1].__name__)
print([c.__module__ for c in mpx.MFnPlugin.__mro__ if c.__module__.startswith("aztek.api")])
print(mpx.MFnPlugin.className(), om.MFnPlugin.className())
print([n for n in names if not hasattr(mpx.MFnPlugin, n)])
print(om.MFnPlugin.kImageFilePriorityDefault, om.MFnPlugin.kImageFilePriorityHighest, om.MFnPlugin.kImageFilePriorityHigh,
      om.MFnPlugin.kImageFilePriorityLow, om.MFnPlugin.kImageFilePriorityLowest, om.MFnPlugin.kDefaultDataLocation)
print(om.MFnPlugin.typeString(om.MFn.kPlugin), om.MFn.kPlugin)
"#
        ),
        &[
            "68 True",
            "aztek.OpenAztek MFnBase",
            "[]",
            "MFnPlugin MFnPlugin",
            "[]",
            "10 0 10 20 30 data",
            "plugin 582",
        ],
    );
}

fn plugin_source() -> &'static str {
    r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx


class Doubler(mpx.MPxNode):
    id = om.MTypeId(0x87071)
    value = om.MObject()
    doubled = om.MObject()

    def __init__(self):
        mpx.MPxNode.__init__(self)

    def compute(self, plug, data):
        if plug == Doubler.doubled:
            out = data.outputValue(Doubler.doubled)
            out.setDouble(data.inputValue(Doubler.value).asDouble() * 2.0)
            data.setClean(plug)


def doublerInit():
    n = om.MFnNumericAttribute()
    Doubler.value = n.create("b3Value", "b3v", om.MFnNumericData.kDouble, 0.0)
    n.setKeyable(True)
    Doubler.addAttribute(Doubler.value)
    m = om.MFnNumericAttribute()
    Doubler.doubled = m.create("b3Doubled", "b3d", om.MFnNumericData.kDouble, 0.0)
    m.setWritable(False)
    Doubler.addAttribute(Doubler.doubled)
    Doubler.attributeAffects(Doubler.value, Doubler.doubled)


def doublerCreator():
    return mpx.asMPxPtr(Doubler())


class RockMatrix(mpx.MPxTransformationMatrix):
    id = om.MTypeId(0x87072)


class Rock(mpx.MPxTransform):
    id = om.MTypeId(0x87073)

    def __init__(self):
        mpx.MPxTransform.__init__(self)


def rockCreator():
    return mpx.asMPxPtr(Rock())


def rockMatrixCreator():
    return mpx.asMPxPtr(RockMatrix())


class Echo(mpx.MPxCommand):
    def doIt(self, args):
        om.MPxCommand.setResult(41)


def echoCreator():
    return mpx.asMPxPtr(Echo())


class Blob(mpx.MPxData):
    def __init__(self):
        mpx.MPxData.__init__(self)
        self.values = []


def blobCreator():
    return mpx.asMPxPtr(Blob())


def initializePlugin(obj):
    p = mpx.MFnPlugin(obj, "Phase2B3", "4.2", "2022")
    p.registerNode("b3Doubler", Doubler.id, doublerCreator, doublerInit)
    p.registerTransform("b3Rock", Rock.id, rockCreator, None, rockMatrixCreator, RockMatrix.id)
    p.registerCommand("b3Echo", echoCreator)
    p.registerData("b3Blob", om.MTypeId(0x87074), blobCreator)


def uninitializePlugin(obj):
    p = mpx.MFnPlugin(obj)
    p.deregisterData(om.MTypeId(0x87074))
    p.deregisterCommand("b3Echo")
    p.deregisterNode(Rock.id)
    p.deregisterNode(Doubler.id)
"#
}

fn registration() {
    let dir = std::env::temp_dir().join(format!("aztek_b3_mfnplugin_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pluginB3.py"), plugin_source()).unwrap();
    let dirs = dir.to_str().unwrap().replace('\\', "/");
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaMPx as mpx\ncmds.newScene()", &[]);
    expect(
        &format!(
            r#"
import os
os.environ["AZTEK_PLUG_IN_PATH"] = "{dirs}"
print(cmds.loadPlugin("pluginB3"))
obj = om.MFnPlugin.findPlugin("pluginB3")
p = mpx.MFnPlugin(obj)
print(obj.isNull(), p.vendor(), p.version(), p.apiVersion(), p.name())
print(p.object() == obj, p.hasObj(obj), p.hasObj(om.MObject()), p.type() == om.MFn.kPlugin)
print(p.setVersion("4.3") is p, cmds.pluginInfo("pluginB3", q=True, version=True))
print(mpx.MFnPlugin.isNodeRegistered("b3Doubler"), mpx.MFnPlugin.isNodeRegistered("b3Rock"), mpx.MFnPlugin.isNodeRegistered("notAType"))
print(p.matrixTypeIdFromXformId(om.MTypeId(0x87073)).id())
n = cmds.createNode("b3Doubler")
cmds.setAttr(n + ".b3Value", 5.0)
print(cmds.nodeType(n), cmds.getAttr(n + ".b3Doubled"))
print(om.MSelectionList().add(n).getDependNode(0).hasFn(om.MFn.kPluginDependNode))
t = cmds.createNode("b3Rock", n="b3rock")
import maya.api.OpenMaya as om2
o = om.MSelectionList().add(t).getDependNode(0)
print(cmds.nodeType(t), o.hasFn(om.MFn.kTransform), om2.MSelectionList().add(t).getDependNode(0).hasFn(om2.MFn.kPluginTransformNode))
print(cmds.b3Echo())
print(om.MFnPlugin.isNodeRegistered("b3Doubler"))
cmds.unloadPlugin("pluginB3")
print(mpx.MFnPlugin.isNodeRegistered("b3Doubler"), mpx.MFnPlugin.isNodeRegistered("b3Rock"))
print([n for n in cmds.pluginInfo(q=True, listPlugins=True) if n == "pluginB3"])
"#
        ),
        &[
            "['pluginB3']",
            "False Phase2B3 4.2 2022 pluginB3",
            "True True False True",
            "True 4.3",
            "True True False",
            "0",
            "b3Doubler 10.0",
            "True",
            "b3Rock True True",
            "41",
            "True",
            "False False",
            "[]",
        ],
    );
}

#[test]
fn rewrite_phase2_mfnplugin() {
    aztek_init();
    class_surface();
    registration();
}
