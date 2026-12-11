//! Phase 1, agent A4: the class names, the node cache hooks and the do-not-write state of the 1.0 classes.
//!
//! The member audit is only the start; each class also gets a behavior check for the members added here.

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

fn mpxnode_cache_and_write_state() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

n = mpx.MPxNode()
print(mpx.MPxNode.className(), n.className())
print(n.doNotWrite())
print(n.setDoNotWrite(True) is None, n.doNotWrite())
status = om.MStatus()
print(n.doNotWrite(status), status.statusCode())
print(n.setDoNotWrite(False) is None, n.doNotWrite())
print(type(n.forceCache()).__name__)
print(n.setMPSafe(True) is None, n._mp_safe)
print(isinstance(n._forceCache(om.MDGContext()), om.MDataBlock))

# The state belongs to the instance, so a second node is unaffected.
a = mpx.MPxNode()
b = mpx.MPxNode()
a.setDoNotWrite(True)
print(a.doNotWrite(), b.doNotWrite())
print(a.setMPSafe(True) is None, b._mp_safe)
"#,
        &[
            "MPxNode MPxNode",
            "False",
            "True True",
            "True 0",
            "True False",
            "MDataBlock",
            "True True",
            "True",
            "True False",
            "True False",
        ],
    );
}

fn mpxnode_this_mobject_identity() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.api.OpenMaya as om2
import maya.OpenMayaMPx as mpx

cmds.newScene()
name = cmds.polyCube(name="identityBox")[0]
old = om.MSelectionList().add(name).getDependNode(0)
new = om2.MSelectionList().add(name).getDependNode(0)
node = mpx.MPxNode()
node._node_id = old._id
obj = node.thisMObject()

print(isinstance(obj, om.MObject), obj.isNull(), obj.hasFn(om.MFn.kDependencyNode))
print(obj._id == old._id, obj._id == new._id, obj.apiType() == old.apiType())
print(obj == old, old == obj)
print(obj == new, new == obj)
"#,
        &[
            "True False True",
            "True True True",
            "True True",
            "True True",
        ],
    );
}

fn mpxassembly_cache_and_write_state() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

a = mpx.MPxAssembly()
print(mpx.MPxAssembly.className(), a.className())
print(a.doNotWrite())
print(a.setDoNotWrite(True) is None, a.doNotWrite())
status = om.MStatus()
print(a.doNotWrite(status), status.statusCode())
print(a.setDoNotWrite(False) is None, a.doNotWrite())
print(type(a.forceCache()).__name__)
print(a.setMPSafe(True) is None, a._mp_safe)

# The assembly's own hooks work on its own state, not on the node base's shared state.
other = mpx.MPxAssembly()
a.setDoNotWrite(True)
print(a.doNotWrite(), other.doNotWrite())
print(a.setMPSafe(True) is None, other._mp_safe)
"#,
        &[
            "MPxAssembly MPxAssembly",
            "False",
            "True True",
            "True 0",
            "True False",
            "MDataBlock",
            "True True",
            "True False",
            "True False",
        ],
    );
}

fn margdatabase_class_name() {
    expect(
        r#"
import maya.OpenMaya as om

syntax = om.MSyntax()
syntax.addArg(om.MSyntax.kLong)
db = om.MArgDatabase(syntax, om.MArgList([7]))
print(om.MArgDatabase.className(), db.className())
print(db.commandArgumentInt(0), len(db.getObjectStrings()))
"#,
        &["MArgDatabase MArgDatabase", "7 1"],
    );
}

fn marglist_class_name() {
    expect(
        r#"
import maya.OpenMaya as om

a = om.MArgList()
a.addArg(True)
a.addArg(4)
a.addArg(2.5)
print(om.MArgList.className(), a.className(), a.length())
print(a.asBool(0), a.asInt(1), a.asDouble(2))
print(a.flagIndex("-x") == 4294967295)
"#,
        &["MArgList MArgList 3", "True 4 2.5", "True"],
    );
}

fn margparser_class_name() {
    expect(
        r#"
import maya.OpenMaya as om

syntax = om.MSyntax()
syntax.addFlag("-n", "-name", om.MSyntax.kString)
parser = om.MArgParser(syntax, om.MArgList(["-n", "box", "rest"]))
print(om.MArgParser.className(), parser.className())
print(parser.isFlagSet("-n"), str(parser.flagArgumentString("-n", 0)), parser.numberOfFlagsUsed())
print(parser.numberOfFlagUses("name"), parser.commandArgumentString(0))
"#,
        &["MArgParser MArgParser", "True box 1", "1 rest"],
    );
}

fn mcommandresult_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
cmds.polyCube(n="box")
out = om.MCommandResult()
om.MGlobal.executeCommand("ls -type transform", out)
print(om.MCommandResult.className(), out.className())
print(out.resultType() == om.MCommandResult.kStringArray)
names = om.MStringArray()
out.getResult(names)
print("box" in [str(n) for n in names])
print(om.MCommandResult().resultType() == om.MCommandResult.kInvalid)
"#,
        &["MCommandResult MCommandResult", "True", "True", "True"],
    );
}

fn mconditionmessage_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
print(om.MConditionMessage.className(), om.MConditionMessage().className())
print(issubclass(om.MConditionMessage, om.MMessage))
print("SomethingSelected" in om.MConditionMessage.getConditionNames())
print(om.MConditionMessage.getConditionState("SomethingSelected"))
"#,
        &["MConditionMessage MConditionMessage", "True", "True", "False"],
    );
}

fn mdagmessage_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
print(om.MDagMessage.className(), om.MDagMessage().className())
print(om.MDagMessage.kParentAdded, om.MDagMessage.kInstanceRemoved, om.MDagMessage.kLast)
print(om.MDagMessage.kAll == (1 << 28) - 1, om.MDagMessage.kScale == 7)
cid = om.MDagMessage.addChildAddedCallback(lambda *a: None)
print(cid > 0, om.MMessage.removeCallback(cid) is None)
"#,
        &["MDagMessage MDagMessage", "0 6 7", "True True", "True True"],
    );
}

fn meventmessage_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
print(om.MEventMessage.className(), om.MEventMessage().className())
print("SelectionChanged" in om.MEventMessage.getEventNames())
seen = []
cid = om.MEventMessage.addEventCallback("SelectionChanged", lambda cd: seen.append(cd), "evt")
cmds.select("persp")
cmds.flushIdleQueue()
om.MMessage.removeCallback(cid)
print(cid > 0, seen)
"#,
        &["MEventMessage MEventMessage", "True", "True ['evt']"],
    );
}

fn mmessage_class_name() {
    expect(
        r#"
import maya.OpenMaya as om

print(om.MMessage.className(), om.MMessage().className())
print(om.MMessage.kDefaultAction, om.MMessage.kDoNotDoAction, om.MMessage.kDoAction)
print(om.MMessage.registeringCallableScript())
print(om.MMessage.setRegisteringCallableScript() is None, om.MMessage.registeringCallableScript())
print(om.MMessage.stopRegisteringCallableScript() is None, om.MMessage.registeringCallableScript())
print(om.MMessage.currentCallbackId())
"#,
        &["MMessage MMessage", "0 1 2", "False", "True True", "True False", "0"],
    );
}

fn mnodemessage_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
cmds.polyCube(n="box")
node = om.MSelectionList().add("box").getDependNode(0)
print(om.MNodeMessage.className(), om.MNodeMessage().className())
print(om.MNodeMessage.kConnectionMade, om.MNodeMessage.kAttributeSet, om.MNodeMessage.kLast)
log = []
cid = om.MNodeMessage.addNodeDirtyCallback(node, lambda *a: log.append("dirty"))
cmds.setAttr("box.tx", 5)
cmds.flushIdleQueue()
om.MMessage.removeCallback(cid)
print(cid > 0, len(log) >= 1)
"#,
        &["MNodeMessage MNodeMessage", "1 8 32768", "True True"],
    );
}

fn mpxcommand_class_name() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

c = mpx.MPxCommand()
print(mpx.MPxCommand.className(), c.className())
print(c.setCommandString("makeThing") is None, str(c.commandString()))
print(c.setUndoable(True) is None, c.isUndoable())
c.setResult(9)
print(c.currentIntResult(), c.currentResultType() == c.kLong)
"#,
        &["MPxCommand MPxCommand", "True makeThing", "True True", "9 True"],
    );
}

fn mpxsurfaceshape_class_name() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx

s = mpx.MPxSurfaceShape()
print(mpx.MPxSurfaceShape.className(), s.className())
print(s.type() == mpx.MPxNode.kSurfaceShape)
print(s.isRenderable(), s.setRenderable(True) is None, s.isRenderable())
print(s.isBounded(), s.canMakeLive(), s.excludeAsPluginShape())
print("className" in dir(mpx.MPxSurfaceShape))
"#,
        &["MPxSurfaceShape MPxSurfaceShape", "True", "False True True", "False False True", "True"],
    );
}

fn mscenemessage_class_name() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
print(om.MSceneMessage.className(), om.MSceneMessage().className())
print(om.MSceneMessage.kSceneUpdate, om.MSceneMessage.kMayaInitialized, om.MSceneMessage.kLast)
cid = om.MSceneMessage.addCallback(om.MSceneMessage.kSceneUpdate, lambda *a: None)
print(cid > 0, om.MMessage.removeCallback(cid) is None)
flag = []
cid = om.MSceneMessage.addCheckCallback(om.MSceneMessage.kBeforeNewCheck, lambda *a: flag.append(True))
print(cid > 0, om.MMessage.removeCallback(cid) is None)
"#,
        &["MSceneMessage MSceneMessage", "0 29 51", "True True", "True True"],
    );
}

fn msyntax_class_name() {
    expect(
        r#"
import maya.OpenMaya as om

syntax = om.MSyntax()
print(om.MSyntax.className(), syntax.className())
syntax.addFlag("-n", "-name", om.MSyntax.kLong)
syntax.setMinObjects(1)
syntax.setMaxObjects(4)
syntax.enableQuery()
syntax.enableEdit(False)
print(syntax.minObjects(), syntax.maxObjects(), syntax.canQuery(), syntax.canEdit())
print([f["name"] for f in syntax.host_flags()])
print(om.MSyntax.kInvalidArgType, om.MSyntax.kLastArgType, om.MSyntax.kLastObjectFormat)
"#,
        &[
            "MSyntax MSyntax",
            "1 4 True False",
            "['name', 'query', 'queried']",
            "0 11 4",
        ],
    );
}

#[test]
fn rewrite_phase1_a4() {
    aztek_init();
    mpxnode_cache_and_write_state();
    mpxnode_this_mobject_identity();
    mpxassembly_cache_and_write_state();
    margdatabase_class_name();
    marglist_class_name();
    margparser_class_name();
    mcommandresult_class_name();
    mmessage_class_name();
    mconditionmessage_class_name();
    mdagmessage_class_name();
    meventmessage_class_name();
    mnodemessage_class_name();
    mpxcommand_class_name();
    mpxsurfaceshape_class_name();
    mscenemessage_class_name();
    msyntax_class_name();
}
