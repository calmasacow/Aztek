//! The Python API 1.0 reference function set: its file, namespace, parent and the nodes it contains.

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

fn reference_members() {
    fresh();
    expect(
        r#"
import os, tempfile
d = tempfile.mkdtemp()
path = os.path.join(d, "linked.ma")
cmds.polyCube(n="src")
cmds.file(rename=path); cmds.file(save=True, type="mayaAscii")
cmds.file(new=True, f=True)
cmds.file(path, reference=True, namespace="ref")
rname = cmds.referenceQuery(path, referenceNode=True)
sel = om.MSelectionList(); sel.add(rname); robj = om.MObject(); sel.getDependNode(0, robj)
fn = om.MFnReference(robj)
print(om.MFnReference.className() == "MFnReference", fn.isValidReference(), fn.name() == rname)
print(fn.fileName(True, True, True).endswith("linked.ma"), fn.fileName(False, False, False).endswith("linked.ma"))
print(fn.associatedNamespace(False), fn.associatedNamespace(True))
print(repr(fn.parentFileName(True, True, True)), fn.parentReference().isNull(), fn.parentAssembly().isNull())
nsel = om.MSelectionList(); nsel.add("ref:src"); nobj = om.MObject(); nsel.getDependNode(0, nobj)
print(fn.containsNode(nobj), fn.containsNodeExactly(nobj), fn.containsNode(robj))
nodes = om.MObjectArray(); print(fn.nodes(nodes) is None, len(nodes) >= 1)
print(fn.isLoaded(), fn.isLocked(), fn.isExportEditsFile())
print(fn.ignoreReferenceEdits(), fn.setIgnoreReferenceEdits(True) is None, fn.ignoreReferenceEdits(), fn.setIgnoreReferenceEdits(False) is None)
"#,
        &[
            "True True True",
            "True True",
            ":ref ref",
            "'' True True",
            "True True False",
            "True True",
            "True False False",
            "False True True True",
        ],
    );
}

#[test]
fn python_api_mfnreference() {
    aztek_init();
    reference_members();
}
