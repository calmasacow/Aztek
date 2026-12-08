//! The Python API 1.0 assembly function set: the documented surface resolves, and every representation call reports the
//! failure the host gives when it has no assembly node.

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

fn assembly_type_and_top_level() {
    fresh();
    expect(
        r#"
fn = om.MFnAssembly()
print(fn.type() == om.MFn.kAssembly, fn.type())
print(type(fn).__name__, fn.className())
top = om.MFnAssembly.getTopLevelAssemblies()
print(type(top).__name__, top.length())
print(isinstance(top, om.MObjectArray), len(top))
"#,
        &[
            "True 1082",
            "MFnAssembly MFnAssembly",
            "MObjectArray 0",
            "True 0",
        ],
    );
}

fn assembly_rejects_other_nodes() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box")
path = om.MDagPath(); sel.getDagPath(0, path)
obj = om.MObject(); sel.getDependNode(0, obj)
for ctor in (lambda: om.MFnAssembly(obj), lambda: om.MFnAssembly(path)):
    failed = False
    try:
        ctor()
    except RuntimeError:
        failed = True
    print(failed)
fn = om.MFnAssembly()
try:
    fn.setObject(obj)
except RuntimeError as e:
    print("incompatible" in str(e))
"#,
        &["True", "True", "True"],
    );
}

fn assembly_representation_failures() {
    fresh();
    expect(
        r#"
fn = om.MFnAssembly()
calls = [
    ("createRepresentation", ("in.ma", "mayaAscii")),
    ("postLoad", ()),
    ("activate", ("rep",)),
    ("getActive", ()),
    ("activateNonRecursive", ("rep",)),
    ("canActivate", ()),
    ("isActive", ("rep",)),
    ("getInitialRep", ()),
    ("getRepresentations", ()),
    ("getRepType", ("rep",)),
    ("getRepLabel", ("rep",)),
    ("repTypes", ()),
    ("deleteRepresentation", ("rep",)),
    ("deleteAllRepresentations", ()),
    ("getRepNamespace", ()),
    ("setRepName", ("rep", "new")),
    ("setRepLabel", ("rep", "label")),
    ("importFile", ("file.ma",)),
    ("getAbsoluteRepNamespace", ()),
    ("isTopLevel", ()),
    ("supportsEdits", ()),
    ("supportsMemberChanges", ()),
    ("canRepApplyEdits", ("rep",)),
    ("handlesAddEdits", ()),
    ("getParentAssembly", ()),
    ("getSubAssemblies", ()),
]
failed = []
for name, args in calls:
    try:
        getattr(fn, name)(*args)
    except RuntimeError as e:
        if "does not exist" in str(e):
            failed.append(name)
print(len(failed), len(calls), failed == [c[0] for c in calls])
missing = [name for name, _ in calls if not callable(getattr(fn, name, None))]
print(missing)
"#,
        &["26 26 True", "[]"],
    );
}

#[test]
fn assembly_python1() {
    assembly_type_and_top_level();
    assembly_rejects_other_nodes();
    assembly_representation_failures();
}
