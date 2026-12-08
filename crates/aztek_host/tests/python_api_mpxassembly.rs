//! The Python API 1.0 assembly plug-in base: a subclass's representations, activation and the base's own defaults.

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
fn python_api_mpxassembly() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
cmds.newScene()

class MyAssembly(mpx.MPxAssembly):
    def __init__(self):
        mpx.MPxAssembly.__init__(self)
        self.reps = {"main": "mayaAscii"}
    def createRepresentation(self, input, type, representation, undoRedo=None):
        self.reps[representation] = type
        return representation
    def getActive(self):
        return "main"
    def getRepresentations(self):
        a = om.MStringArray()
        for k in sorted(self.reps):
            a.append(k)
        return a
    def getRepType(self, rep):
        return self.reps.get(rep, "")
    def getRepLabel(self, rep):
        return rep.upper()
    def repTypes(self):
        a = om.MStringArray(); a.append("mayaAscii"); return a
    def deleteRepresentation(self, rep):
        self.reps.pop(rep, None)
        return None
    def deleteAllRepresentations(self):
        self.reps.clear()
        return None
    def setRepName(self, rep, newName):
        self.reps[newName] = self.reps.pop(rep)
        return newName
    def setRepLabel(self, rep, label):
        return None
    def activateRep(self, rep):
        self.activated = rep
        return rep in self.reps

a = MyAssembly()
print(a.type() == mpx.MPxNode.kAssembly, a.type(), a.className(), a.typeName() == "", a.typeId().id(), a.name() == "", a.thisMObject().isNull())
print(a.getRepNamespace() == "", a.updateRepNamespace("ns") is None, a.getRepNamespace())
print(a.supportsEdits(), a.supportsMemberChanges(), a.handlesAddEdits(), a.canRepApplyEdits("main"), a.activating())
print(a.isActive("main"), a.activate("main"), a.isActive("main"), a.activated)
print(a.getActive(), list(a.getRepresentations()), a.getRepType("main"), a.getRepLabel("main"), list(a.repTypes()))
print(a.createRepresentation("in.ma", "mayaAscii", "second"), a.getRepType("second"))
print(a.setRepName("second", "third"), a.getRepType("third"))
print(a.setRepLabel("third", "label") is None, a.deleteRepresentation("third") is None, list(a.getRepresentations()))
print(a.deleteAllRepresentations() is None, list(a.getRepresentations()))
print(a.performInactivate(), a.isActive("main"))
print(a.setExistWithoutInConnections(False) is None, a.existWithoutInConnections())
print(a.setExistWithoutOutConnections(False) is None, a.existWithoutOutConnections())
out = []
print(a.getInitialRep(om.MObject(), out) == "", out)
print(a.beforeSave() is None, a.postLoad() is None, a.memberAdded(om.MObject()) is None, a.memberRemoved(om.MObject()) is None)
print(a.preApplyEdits() is None, a.preUnapplyEdits() is None, a.postApplyEdits() is None, a.postUnapplyEdits() is None, a.postActivateRep("main") is None, a.addEdits() is None)

b = mpx.MPxAssembly()
for name, args in (("getActive", ()), ("getRepresentations", ()), ("repTypes", ()), ("getRepType", ("r",)),
                   ("getRepLabel", ("r",)), ("deleteRepresentation", ("r",)), ("deleteAllRepresentations", ()),
                   ("setRepName", ("r", "n")), ("setRepLabel", ("r", "l")), ("activateRep", ("r",)),
                   ("createRepresentation", ("i", "t", "r"))):
    try:
        getattr(b, name)(*args)
        print(name, "no failure")
    except RuntimeError as e:
        print(name, "implemented" in str(e).lower())
try:
    b.activate("r")
    print("no failure")
except RuntimeError:
    print("activate needs the plug-in")
try:
    b.addSetAttrEdit("a", "b", "c")
    print("no failure")
except RuntimeError as e:
    print("edit store" in str(e).lower())
try:
    b.addParentEdit("a", "b", "c", "d")
    print("no failure")
except RuntimeError as e:
    print("edit store" in str(e).lower())
"#,
        &[
            "True 22 MPxAssembly True 0 True True",
            "True True ns",
            "False False False False False",
            "False True True main",
            "main ['main'] mayaAscii MAIN ['mayaAscii']",
            "second mayaAscii",
            "third mayaAscii",
            "True True ['main']",
            "True []",
            "True False",
            "True False",
            "True False",
            "True [False]",
            "True True True True",
            "True True True True True True",
            "getActive True",
            "getRepresentations True",
            "repTypes True",
            "getRepType True",
            "getRepLabel True",
            "deleteRepresentation True",
            "deleteAllRepresentations True",
            "setRepName True",
            "setRepLabel True",
            "activateRep True",
            "createRepresentation True",
            "activate needs the plug-in",
            "True",
            "True",
        ],
    );
}
