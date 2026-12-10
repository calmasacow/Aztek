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

fn run(src: &str) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    for (k, t) in log() {
        if k == 2 || k == 3 {
            eprintln!("{k}: {t}");
        }
    }
}

#[test]
fn probe_namespace() {
    aztek_init();
    run(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
M = om.MNamespace
print(M.className(), M.rootNamespace(), M.currentNamespace(), M.relativeNames())
print(M.validateName("hello"), M.validateName("bad-name"))
print(M.addNamespace("alpha"), M.namespaceExists("alpha"))
print(M.getNamespaces().length(), M.getNamespaces())
print(M.addNamespace("beta", "alpha"), M.namespaceExists("alpha:beta"))
print(M.getNamespaces("alpha"), M.getNamespaces("alpha", True))
print(M.getNamespaces(True).length())
print(M.parentNamespace())
M.setCurrentNamespace("alpha")
print(M.currentNamespace(), M.parentNamespace(), M.makeNamepathAbsolute("x"))
print(M.getNamespaceFromName("alpha:beta:node"), M.stripNamespaceFromName("alpha:beta:node"), M.stripNamespaceFromName("node"))
cmds.polyCube(n="box")
print("DBG", cmds.namespaceInfo(":alpha", listOnlyDependencyNodes=True, recurse=False), M.getNamespaceObjects("alpha").length(), M.getNamespaceObjects("alpha", True).length())
M.setCurrentNamespace(":")
M.moveNamespace("alpha:beta", "")
print(M.namespaceExists("alpha:beta"), M.namespaceExists("alpha"), M.getNamespaces("alpha").length())
M.renameNamespace("alpha", "gamma")
print(M.namespaceExists("alpha"), M.namespaceExists("gamma"), M.getNamespaceObjects("gamma").length())
print(M.removeNamespace("gamma", True), M.namespaceExists("gamma"))
try:
    M.setRelativeNames(True); print("rel ok")
except RuntimeError:
    print("rel refused")
print(M.setRelativeNames(False), M.relativeNames())
names = "addNamespace validateName currentNamespace setCurrentNamespace getNamespaces namespaceExists parentNamespace removeNamespace renameNamespace getNamespaceObjects moveNamespace rootNamespace relativeNames setRelativeNames getNamespaceFromName stripNamespaceFromName makeNamepathAbsolute className".split()
print(len([n for n in names if hasattr(M, n)]), [n for n in names if not hasattr(M, n)])
"#,
    );
}

#[test]
fn probe_plug() {
    aztek_init();
    run(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="a")
sel = om.MSelectionList(); sel.add("a")
o = om.MObject(); sel.getDependNode(0, o)
fa = om.MFnDependencyNode(o)
p = fa.findPlug("tx")
print("plug", p.name(), p.asInt64())
import sys
mod = sys.modules["maya.OpenMaya"]
print("map", [(k.__name__, v.__name__, v.__module__) for k, v in mod._V1.items() if k.__name__ == "MObject"])
at = fa.attribute("translateY")
print("attr", type(at).__name__, type(at).__module__, at._kind, repr(at._attr), isinstance(at, om.MObject))
print("slots", type(at).__slots__, om.MObject.__slots__, hasattr(at, "__dict__"), hasattr(om.MObject(), "__dict__"), type(at).__bases__, om.MObject.__bases__)
print("direct", type(mod._to1(at)).__name__, type(mod._to1(at)).__module__)
try:
    at.__class__ = om.MObject
    print("assign ok", type(at).__module__)
except Exception as e:
    print("assign fail", type(e).__name__, e)
p.setAttribute(at)
cmds.setAttr("a.tx", 0.0)
print("dbg", repr(p._value()), repr(p._info().get("default")), p._value() == p._info().get("default"))
arr0 = om.MStringArray(); p.getSetAttrCmds(arr0, om.MPlug.kNonDefault); print("cmds", arr0.length(), list(arr0))
arr = om.MStringArray(); print(p.getSetAttrCmds(arr, om.MPlug.kNonDefault) is None, arr.length())
"#,
    );
}
