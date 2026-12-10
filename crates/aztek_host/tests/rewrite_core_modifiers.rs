//! The API 1.0 graph and DAG modifiers: the queued edits, their undo, and node creation.

use std::ffi::{CStr, CString};
use std::sync::Mutex;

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

static LOCK: Mutex<()> = Mutex::new(());

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

#[test]
fn rewrite_core_dg_modifier() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="a"); cmds.polyCube(n="b")
def fn(name):
    sel = om.MSelectionList(); sel.add(name); o = om.MObject(); sel.getDependNode(0, o)
    return om.MFnDependencyNode(o)
fa, fb = fn("a"), fn("b")

mod = om.MDGModifier()
made = mod.createNode("transform")
mod.doIt()
print(cmds.objExists("transform1"), made.apiType() == om.MFn.kTransform)
mod.undoIt(); print(cmds.objExists("transform1"))
mod.doIt(); print(cmds.objExists("transform1"))
mod.undoIt()

rename = om.MDGModifier(); print(rename.renameNode(fa.object(), "renamed") is rename); rename.doIt()
print(cmds.objExists("renamed"), cmds.objExists("a"))
rename.undoIt(); print(cmds.objExists("a"), cmds.objExists("renamed"))

src = fa.findPlug("tx"); dst = fb.findPlug("ty")
link = om.MDGModifier(); print(link.connect(src, dst) is link); link.doIt()
print(cmds.isConnected("a.tx", "b.ty"))
link.undoIt(); print(cmds.isConnected("a.tx", "b.ty"))
cut = om.MDGModifier(); cut.disconnect(src, dst) if False else None
cut.connect(src, dst); cut.doIt(); print(cmds.isConnected("a.tx", "b.ty"))
cut.disconnect(src, dst); cut.doIt(); print(cmds.isConnected("a.tx", "b.ty"))

drop = om.MDGModifier(); drop.deleteNode(fb.object()); drop.doIt(); print(cmds.objExists("b"))
drop.undoIt(); print(cmds.objExists("b"), cmds.objExists("bShape"))

lock = om.MDGModifier(); lock.setNodeLockState(fa.object(), True); lock.doIt()
print(fa.isLocked()); lock.undoIt(); print(fa.isLocked())

cmd = om.MDGModifier(); cmd.commandToExecute('setAttr "a.tx" 6'); cmd.doIt(); print(cmds.getAttr("a.tx"))
cmd.undoIt(); print(cmds.getAttr("a.tx"))
py = om.MDGModifier(); py.pythonCommandToExecute("import maya.cmds as c; c.setAttr('a.tx', 3)"); py.doIt(); print(cmds.getAttr("a.tx"))

print(om.MDGModifier.className(), om.MDagModifier.className())
try:
    om.MDGModifier().setMetadata(fa.object(), None); print("meta")
except RuntimeError as e:
    print("meta", "kNotImplemented" in str(e))
print(type(om.MDGModifier().deleteMetadata(fa.object())).__name__)
"#,
        &[
            "True True",
            "False",
            "True",
            "True",
            "True False",
            "True False",
            "True",
            "True",
            "False",
            "True",
            "False",
            "False",
            "True False",
            "True",
            "False",
            "6.0",
            "6.0",
            "3.0",
            "MDGModifier MDagModifier",
            "meta True",
            "MDGModifier",
        ],
    );
}

#[test]
fn rewrite_core_dag_modifier() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="a")
sel = om.MSelectionList(); sel.add("a"); parent = om.MObject(); sel.getDependNode(0, parent)
dag = om.MDagModifier()
kid = dag.createNode("transform", parent)
dag.doIt()
print(kid is not None, cmds.listRelatives("a", children=True) is not None)
path = om.MDagPath.getAPathTo(kid)
print(path.fullPathName().startswith("|a|"), path.length())
dag.undoIt(); print(cmds.objExists(path.fullPathName()) if False else len(cmds.listRelatives("a", children=True) or []))

dag2 = om.MDagModifier(); other = cmds.group(em=True, n="other")
sel2 = om.MSelectionList(); sel2.add("other"); target = om.MObject(); sel2.getDependNode(0, target)
kid2 = dag2.createNode("transform"); dag2.doIt()
sel3 = om.MSelectionList(); sel3.add("transform1"); kobj = om.MObject(); sel3.getDependNode(0, kobj)
print(dag2.reparentNode(kobj, target) is dag2); dag2.doIt()
print(cmds.listRelatives("other", children=True))
dag2.undoIt(); print(cmds.listRelatives("other", children=True))
"#,
        &[
            "True True",
            "True 2",
            "1",
            "True",
            "['transform1']",
            "None",
        ],
    );
}
