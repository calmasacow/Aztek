//! maya.OpenMaya.MFnContainerNode: a container's members and subcontainers, its published nodes and the current one.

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

fn container_contents() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
cmds.polyCube(n="box")
grp = cmds.group(em=True, n="grp")
cmds.parent("box", grp)
cont = cmds.container(n="cont", addNode=[grp])

sel = om.MSelectionList(); sel.add(cont); obj = om.MObject(); sel.getDependNode(0, obj)
fn = om.MFnContainerNode(obj)
print(not fn.object().isNull(), fn.className(), fn.type() == om.MFn.kContainer)
print(fn.isCurrent())

mem = om.MObjectArray()
print(fn.getMembers(mem) is None, mem.length())
print([om.MFnDependencyNode(mem[i]).name() for i in range(mem.length())])

subs = om.MObjectArray()
print(fn.getSubcontainers(subs) is None, subs.length())

inner = cmds.container(n="inner")
cmds.container(cont, edit=True, addNode=[inner])
mem2 = om.MObjectArray(); fn.getMembers(mem2)
print(mem2.length(), sorted(om.MFnDependencyNode(mem2[i]).name() for i in range(mem2.length())))
subs2 = om.MObjectArray(); fn.getSubcontainers(subs2)
print(subs2.length(), om.MFnDependencyNode(subs2[0]).name())
print([fn.kParentAnchor, fn.kChildAnchor, fn.kGeneric])

root = om.MObject(); print(fn.getRootTransform(root) is None, root.isNull())
parent = om.MObject(); print(fn.getParentContainer(parent) is None, parent.isNull())

names = om.MStringArray(); nodes = om.MObjectArray()
print(fn.getPublishedNodes(fn.kGeneric, names, nodes) is None, names.length(), nodes.length())
pn = om.MStringArray(); print(fn.getPublishedNames(pn, False) is None, pn.length())
plugs = om.MPlugArray(); pnames = om.MStringArray()
print(fn.getPublishedPlugs(plugs, pnames) is None, plugs.length(), pnames.length())

print(fn.makeCurrent() is None, fn.isCurrent(), not om.MFnContainerNode.getCurrentAsMObject().isNull())
other = cmds.container(n="other")
sel.add(other); other_obj = om.MObject(); sel.getDependNode(1, other_obj)
print(om.MFnContainerNode(other_obj).isCurrent())
print(fn.makeCurrent(False) is None, fn.isCurrent(), om.MFnContainerNode.getCurrentAsMObject().isNull())

print(fn.clear() is None, cmds.container(cont, q=True, nodeList=True))
after = om.MObjectArray(); fn.getMembers(after); print(after.length())
print(fn.isCurrent())
"#,
        &[
            "True MFnContainerNode True",
            "False",
            "True 1",
            "['grp']",
            "True 0",
            "2 ['grp', 'inner']",
            "1 inner",
            "[0, 1, 2]",
            "True True",
            "True True",
            "True 0 0",
            "True 0",
            "True 0 0",
            "True True True",
            "False",
            "True False True",
            "True []",
            "0",
            "False",
        ],
    );
}

fn rejects_other_nodes() {
    expect(
        r#"
cmds.newScene()
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); obj = om.MObject(); sel.getDependNode(0, obj)
empty = om.MFnContainerNode()
print(empty.object().isNull(), empty.isCurrent(), om.MFnContainerNode.getCurrentAsMObject().isNull())
for make in (lambda: om.MFnContainerNode(obj),):
    try:
        make()
        print("accepted")
    except RuntimeError as e:
        print(type(e).__name__, "incompatible" in str(e))
try:
    empty.getMembers()
except RuntimeError as e:
    print(type(e).__name__)
"#,
        &[
            "True False True",
            "RuntimeError True",
            "RuntimeError",
        ],
    );
}

#[test]
fn container_node() {
    container_contents();
    rejects_other_nodes();
}
