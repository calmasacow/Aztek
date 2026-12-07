//! MDGModifier's Python 1.0 queue: node lock, attribute rename, 64-bit plug values, array elements, extension
//! attributes and the metadata calls, each applied and undone through the modifier.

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

#[test]
fn python_api_dgmodifier() {
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="cube")
sel = om.MSelectionList(); sel.add("cube"); node = om.MObject(); sel.getDependNode(0, node)
fn = om.MFnDependencyNode(node)
print(fn.isLocked())
lock = om.MDGModifier(); print(type(lock.setNodeLockState(node, True)).__name__); lock.doIt()
print(fn.isLocked())
lock.undoIt()
print(fn.isLocked())

na = om.MFnNumericAttribute(); attr = na.create("oldLong", "oldShort", om.MFnNumericData.kLong, 3)
fn.addAttribute(attr)
cmds.setAttr("cube.oldLong", 12)
rename = om.MDGModifier(); rename.renameAttribute(node, attr, "ns", "nl"); rename.doIt()
print(cmds.attributeQuery("nl", node="cube", exists=True), cmds.attributeQuery("nl", node="cube", shortName=True), cmds.getAttr("cube.nl"), cmds.attributeQuery("oldLong", node="cube", exists=True))
rename.undoIt()
print(cmds.attributeQuery("oldLong", node="cube", exists=True), cmds.attributeQuery("oldLong", node="cube", shortName=True), cmds.getAttr("cube.oldLong"))

big = om.MFnNumericAttribute(); bigAttr = big.create("big", "bg", om.MFnNumericData.kLong, 1)
fn.addAttribute(bigAttr)
value = fn.findPlug("big", False)
moved = om.MDGModifier(); moved.newPlugValueInt64(value, 8589934593); moved.doIt()
print(cmds.getAttr("cube.big"))
moved.undoIt()
print(cmds.getAttr("cube.big"))

cmds.addAttr("cube", longName="multi", shortName="mul", attributeType="long", multi=True)
cmds.setAttr("cube.multi[0]", 4)
cmds.setAttr("cube.multi[1]", 6)
array = fn.findPlug("multi", False)
first = array.elementByLogicalIndex(0)
drop = om.MDGModifier(); drop.removeMultiInstance(first, False); drop.doIt()
print(fn.findPlug("multi", False).numElements())
drop.undoIt()
print(fn.findPlug("multi", False).numElements(), cmds.getAttr("cube.multi[0]"))

ext = om.MFnNumericAttribute(); extension = ext.create("extLong", "extShort", om.MFnNumericData.kLong, 5)
add = om.MDGModifier(); add.addExtensionAttribute("transform", extension); add.doIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True), cmds.getAttr("cube.extLong"))
add.undoIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True))

again = om.MDGModifier(); again.addExtensionAttribute("transform", extension); again.doIt()
remove = om.MDGModifier(); remove.removeExtensionAttribute("transform", extension); remove.doIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True))
remove.undoIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True))

unset = om.MDGModifier()
cmds.setAttr("cube.extLong", 9)
unset.removeExtensionAttributeIfUnset("transform", extension); unset.doIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True), cmds.getAttr("cube.extLong"))
kept = om.MDGModifier(); kept.removeExtensionAttribute("transform", extension); kept.doIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True))
kept.undoIt()
print(cmds.attributeQuery("extLong", node="cube", exists=True))

plugin = om.MDGModifier()
print(plugin.linkExtensionAttributeToPlugin(None, extension) is plugin, plugin.unlinkExtensionAttributeFromPlugin(None, extension) is plugin)
try:
    om.MDGModifier().setMetadata(node, None)
    print("metadata accepted")
except RuntimeError as exc:
    print("metadata", "kNotImplemented" in str(exc))
print(type(om.MDGModifier().deleteMetadata(node)).__name__)
"#,
        &[
            "False",
            "MDGModifier",
            "True",
            "False",
            "True ns 12 False",
            "True oldShort 12",
            "8589934593",
            "1",
            "1",
            "2 4",
            "True 5",
            "False",
            "False",
            "True",
            "True 9",
            "False",
            "True",
            "True True",
            "metadata True",
            "MDGModifier",
        ],
    );
}
