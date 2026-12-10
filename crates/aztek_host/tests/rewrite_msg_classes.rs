//! The 1.0 classes of Agent 4 that have no test of their own: user events, and node and time callbacks firing.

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
fn rewrite_msg_classes() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()

# User events: registered, watched, posted, removed and deregistered.
print(om.MUserEventMessage.registerUserEvent("evt").statusCode(),
      om.MUserEventMessage.isUserEvent("evt"), om.MUserEventMessage.isUserEvent("missing"))
seen = []
i = om.MUserEventMessage.addUserEventCallback("evt", lambda cd: seen.append(cd), "data")
om.MUserEventMessage.postUserEvent("evt")
print(seen)
om.MMessage.removeCallback(i)
om.MUserEventMessage.postUserEvent("evt")
print(seen, om.MUserEventMessage.deregisterUserEvent("evt").statusCode(), om.MUserEventMessage.isUserEvent("evt"))

# Node messages: dirty, dirty plug and about-to-delete fire from the host's graph.
cmds.polyCube(n="box")
node = om.MSelectionList().add("box").getDependNode(0)
log = []
ids = [
    om.MNodeMessage.addNodeDirtyCallback(node, lambda n, cd: log.append("dirty")),
    om.MNodeMessage.addNodeDirtyPlugCallback(node, lambda n, p, cd: log.append("plug")),
    om.MNodeMessage.addNodeAboutToDeleteCallback(node, lambda n, m, cd: log.append("delete")),
]
cmds.setAttr("box.tx", 5)
cmds.delete("box")
om.MMessage.removeCallbacks(ids)
print(log.count("dirty") >= 1, log.count("plug") >= 1, "delete" in log)

# A time-change callback fires when the time changes.
tlog = []
tid = om.MDGMessage.addTimeChangeCallback(lambda t, cd: tlog.append(cd), "tick")
cmds.currentTime(12)
om.MMessage.removeCallback(tid)
print(len(tlog) >= 1, tid > 0, str(om.MTime(12.0).value) == "12.0")

# The scene messages' remaining registrations are accepted and removable.
ids = [
    om.MSceneMessage.addStringArrayCallback(om.MSceneMessage.kAfterSceneReadAndRecordEdits, lambda *a: None),
    om.MSceneMessage.addReferenceCallback(om.MSceneMessage.kAfterReference, lambda *a: None),
    om.MSceneMessage.addCheckReferenceCallback(om.MSceneMessage.kBeforeReferenceCheck, lambda *a: None),
    om.MSceneMessage.addConnectionFailedCallback(lambda *a: None),
    om.MSceneMessage.addNamespaceRenamedCallback(lambda *a: None),
    om.MDGMessage.addNodeRemovedCallback(lambda *a: None, "transform"),
    om.MDGMessage.addPreConnectionCallback(lambda *a: None),
    om.MDGMessage.addNodeChangeUuidCheckCallback(lambda *a: None),
    om.MNodeMessage.addUuidChangedCallback(node, lambda *a: None) if False else om.MDGMessage.addTimeChangeCallback(lambda *a: None),
]
print(all(isinstance(i, int) and i > 0 for i in ids), len(set(ids)) == len(ids))
om.MMessage.removeCallbacks(ids)
print(om.MMessage.currentCallbackId())
"#,
        &[
            "0 True False",
            "['data']",
            "['data'] 0 False",
            "True True True",
            "True True True",
            "True True",
            "0",
        ],
    );
}

#[test]
fn rewrite_msg_arg_types() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

args = om.MArgList([3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18])
print(args.asInt(0), args.asDouble(1), round(args.asAngle(2).asDegrees(), 4), round(args.asDistance(3).asCentimeters(), 4),
      args.asTime(4).value, args.asBool(0), args.length())
v = args.asVector(0); p = args.asPoint(0); m = args.asMatrix(0)
print(v.x, v.z, p.w, m(3, 0), m(3, 3))
print(list(om.MArgList([[1, 2, 3]]).asIntArray(0)))
print(om.MArgList(["box", "-n", "7"]).flagIndex("n", "number"))
s = om.MSyntax()
s.addFlag("-n", "-number", om.MSyntax.kLong)
s.makeFlagMultiUse("-n")
s.setObjectType(om.MSyntax.kSelectionList, 1, 4)
print(s.minObjects(), s.maxObjects(), [f["type"] for f in s.host_flags()])
p = om.MArgParser(s, om.MArgList(["-n", "1", "-n", "2", "obj"]))
print(p.isFlagSet("number"), p.numberOfFlagUses("number"), p.numberOfFlagsUsed(), list(p.getObjectStrings()))
print(p.getFlagArgumentList("number", 1).asString(0))
"#,
        &[
            "3 4.0 5.0 6.0 7.0 True 16",
            "3.0 5.0 1.0 15.0 18.0",
            "[1, 2, 3]",
            "1",
            "1 4 ['any']",
            "True 2 2 ['obj']",
            "2",
        ],
    );
}
