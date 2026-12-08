//! The Python API 1.0 DAG node members that remain: instancing, object colour, the model and child removal.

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

fn instance_members() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnDagNode(dp)
print(fn.isInstanceable(), fn.isInstanced(), fn.isInstanced(False))
print(fn.setInstanceable(False) is fn, fn.isInstanceable())
print(fn.setInstanceable(True) is fn, fn.isInstanceable())
copy = cmds.instance("box")[0]
print(copy != "box", fn.isInstanced())
print(fn.instanceCount(True))
"#,
        &[
            "True False False",
            "True False",
            "True True",
            "True True",
            "1",
        ],
    );
}

fn colour_and_model() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
cmds.setAttr("box.objectColorRGB", 0.25, 0.5, 0.75, type="double3")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnDagNode(dp)
c = fn.objectColorRGB()
print(type(c).__name__, round(c.r, 4), round(c.g, 4), round(c.b, 4))
shape = om.MDagPath(dp); shape.extendToShape()
fs = om.MFnDagNode(shape)
c2 = fs.objectColorRGB()
print(type(c2).__name__)
for node in (fn, fs):
    try:
        node.model()
        print("model")
    except RuntimeError:
        print("no model")
print(fn.isInstancedAttribute("translate"), fn.isInstancedAttribute("objectColorRGB"))
try:
    fn.isInstancedAttribute("noSuchAttribute")
    print("accepted")
except RuntimeError:
    print("missing")
"#,
        &[
            "MColor 0.25 0.5 0.75",
            "MColor",
            "no model",
            "no model",
            "False False",
            "missing",
        ],
    );
}

fn child_removal() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="a"); cmds.polyCube(n="b")
cmds.group("a", "b", n="grp")
sel = om.MSelectionList(); sel.add("grp"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnDagNode(dp)
print(fn.childCount())
print(fn.removeChildAt(0) is fn, fn.childCount())
print((cmds.listRelatives("a", parent=True) or []) == [])
print(fn.child(0) == fn.child(0), fn.child(0) is not None)
try:
    fn.removeChildAt(5)
    print("no failure")
except RuntimeError:
    print("range")
except IndexError:
    print("range")
"#,
        &["2", "True 1", "True", "True True", "range"],
    );
}

#[test]
fn dag_node_python1() {
    instance_members();
    colour_and_model();
    child_removal();
}
