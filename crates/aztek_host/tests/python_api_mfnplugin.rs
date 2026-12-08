//! maya.OpenMaya.MFnPlugin: the registration surface a plug-in uses, beyond commands, nodes, data and translators.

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
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaMPx as mpx\ncmds.newScene()", &[]);
}

fn registration() {
    let dir = std::env::temp_dir().join(format!("aztek_mfnplugin_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("pluginSurfaceV1.py"),
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx


class PluginNode(mpx.MPxNode):
    def __init__(self):
        mpx.MPxNode.__init__(self)


class PluginTransform(mpx.MPxTransform):
    def __init__(self):
        mpx.MPxTransform.__init__(self)


def nodeCreator():
    return mpx.asMPxPtr(PluginNode())


def transformCreator():
    return mpx.asMPxPtr(PluginTransform())


def matrixCreator():
    return mpx.asMPxPtr(mpx.MPxTransformationMatrix())


def cmdCreator():
    return mpx.asMPxPtr(mpx.MPxCommand())


def initializePlugin(mobject):
    p = mpx.MFnPlugin(mobject, "Surface", "1.0", "Any")
    p.registerNode("surfaceApiNode", om.MTypeId(0x87040), nodeCreator, None)


def uninitializePlugin(mobject):
    p = mpx.MFnPlugin(mobject)
    p.deregisterNode(om.MTypeId(0x87040))
"#,
    )
    .unwrap();
    let dirs = dir.to_str().unwrap().replace('\\', "/");
    fresh();
    expect(
        &format!(
            r#"
import os
os.environ["AZTEK_PLUG_IN_PATH"] = "{dirs}"

class TestCommand(mpx.MPxCommand):
    def __init__(self):
        mpx.MPxCommand.__init__(self)

class TestTransform(mpx.MPxTransform):
    def __init__(self):
        mpx.MPxTransform.__init__(self)

def cmdCreator():
    return mpx.asMPxPtr(TestCommand())

def transformCreator():
    return mpx.asMPxPtr(TestTransform())

def matrixCreator():
    return mpx.asMPxPtr(mpx.MPxTransformationMatrix())

print(cmds.loadPlugin("pluginSurfaceV1"))
obj = om.MFnPlugin.findPlugin("pluginSurfaceV1")
print(obj.isNull(), om.MFnPlugin.findPlugin("noSuchPlugin").isNull())

p = om.MFnPlugin(obj)
print(p.setVersion("2.5") is p, cmds.pluginInfo("pluginSurfaceV1", q=True, version=True))
print(om.MFnPlugin.isNodeRegistered("surfaceApiNode"), om.MFnPlugin.isNodeRegistered("transform"), om.MFnPlugin.isNodeRegistered("notANodeType"))
print(p.matrixTypeIdFromXformId(om.MTypeId(0x87040)).id())

info = object()
p.setCallableInfo(info)
print(p.getCallableInfo() is info)
print(om.MFnPlugin.registeringCallableScript())
om.MFnPlugin.setRegisteringCallableScript()
print(om.MFnPlugin.registeringCallableScript())
print(p.registerUIStrings(lambda: None, "pluginStrings") is p)

# A menu item made and taken away again.
menu = cmds.menu("surfacePluginMenu", label="Surface", parent="MayaWindow")
names = p.addMenuItem("surfaceDoThing", "Do Thing", menu, "print", "'it works'")
print(len(names), cmds.menuItem(names[0], q=True, label=True), cmds.menuItem(names[0], q=True, command=True))
boxNames = p.addMenuItem("surfaceDoOther", menu, "print", "'plain'", True)
print(len(boxNames), cmds.menuItem(boxNames[0], q=True, label=True))
print(p.removeMenuItem(names) is p, cmds.menuItem(names[0], exists=True))

# Every paired registration keeps its entry and lets go of it again.
def once(add, drop):
    add()
    try:
        add()
        duplicate = False
    except RuntimeError:
        duplicate = True
    drop()
    return duplicate

print(
    once(lambda: p.registerDevice("dev", cmdCreator), lambda: p.deregisterDevice("dev")),
    once(lambda: p.registerURIFileResolver("urires", "s3", cmdCreator), lambda: p.deregisterURIFileResolver("urires")),
    once(lambda: p.registerIkSolver("solver", cmdCreator), lambda: p.deregisterIkSolver("solver")),
    once(lambda: p.registerCacheFormat("cachefmt", cmdCreator), lambda: p.deregisterCacheFormat("cachefmt")),
    once(lambda: p.registerDragAndDropBehavior("dnd", cmdCreator), lambda: p.deregisterDragAndDropBehavior("dnd")),
    once(lambda: p.registerDisplayFilter("filter", "Filter", "drawdb/geometry"), lambda: p.deregisterDisplayFilter("filter")),
    once(lambda: p.registerEvaluator("eval", 100, cmdCreator), lambda: p.deregisterEvaluator("eval")),
    once(lambda: p.registerTopologyEvaluator("topoeval", 50, cmdCreator), lambda: p.deregisterTopologyEvaluator("topoeval")),
    once(lambda: p.registerRenderer("renderer", cmdCreator), lambda: p.deregisterRenderer("renderer")),
    once(lambda: p.registerAttributePatternFactory("patterns", cmdCreator), lambda: p.deregisterAttributePatternFactory("patterns")),
    once(lambda: p.registerAnimCurveInterpolator("interp", 7, cmdCreator), lambda: p.deregisterAnimCurveInterpolator("interp")),
    once(lambda: p.registerImageFile("imagefmt", cmdCreator, ["ifm"], p.kImageFilePriorityHigh), lambda: p.deregisterImageFile("imagefmt")),
    once(lambda: p.registerRenderPassImpl("passimpl", None, cmdCreator), lambda: p.deregisterRenderPassImpl("passimpl")),
    once(lambda: p.registerMaterialInfo("materialinfo", cmdCreator), lambda: p.unregisterMaterialInfo("materialinfo")),
    once(lambda: p.registerBakeEngine("bakeengine", cmdCreator), lambda: p.unregisterBakeEngine("bakeengine")),
)

# Commands that are not plain commands register and go the same way.
print(p.registerControlCommand("ctlCmd", cmdCreator) is p, p.deregisterControlCommand("ctlCmd") is p)
print(p.registerModelEditorCommand("medCmd", cmdCreator, cmdCreator) is p, p.deregisterModelEditorCommand("medCmd") is p)
print(p.registerConstraintCommand("conCmd", cmdCreator) is p, p.deregisterConstraintCommand("conCmd") is p)
print(p.registerContextCommand("ctxCmd", cmdCreator, "ctxTool", cmdCreator) is p)
print(p.deregisterContextCommand("ctxCmd", "ctxTool") is p)
print(p.registerContextCommand("ctxCmd2", cmdCreator) is p, p.deregisterContextCommand("ctxCmd2") is p)

# A transform registers a node type and an id lookup answers the documented empty id.
tid = om.MTypeId(0x87041)
print(p.registerTransform("surfaceTransform", tid, transformCreator, None, matrixCreator, om.MTypeId(0x87042)) is p)
print(om.MFnPlugin.isNodeRegistered("surfaceTransform"), p.matrixTypeIdFromXformId(tid).id())
p.deregisterNode(tid)
print(om.MFnPlugin.isNodeRegistered("surfaceTransform"))
"#
        ),
        &[
            "['pluginSurfaceV1']",
            "False True",
            "True 2.5",
            "True True False",
            "0",
            "True",
            "False",
            "True",
            "True",
            "1 Do Thing print 'it works'",
            "1 surfaceDoOther",
            "True False",
            "True True True True True True True True True True True True True True True",
            "True True",
            "True True",
            "True True",
            "True",
            "True",
            "True True",
            "True",
            "True 0",
            "False",
        ],
    );
}

#[test]
fn python_api_mfnplugin() {
    aztek_init();
    registration();
}
