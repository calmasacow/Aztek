//! maya.OpenMaya.MItGeometry: the current element's component and its position index over a mesh and a curve.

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

fn elements() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()

it = om.MItGeometry(dp)
print(it.count(), it.index(), it.positionIndex())
part = it.component()
print(part.isNull(), part.apiType() == om.MFn.kMeshVertComponent, list(om.MFnSingleIndexedComponent(part).getElements()))
it.next()
print(it.index(), it.positionIndex(), list(om.MFnSingleIndexedComponent(it.component()).getElements()))
it.reset()
print(it.index(), it.positionIndex())

single = om.MFnSingleIndexedComponent()
co = single.create(om.MFn.kMeshVertComponent)
single.addElements([2, 5, 7])
it2 = om.MItGeometry(dp, co)
pairs = []
while not it2.isDone():
    pairs.append((it2.index(), it2.positionIndex(), list(om.MFnSingleIndexedComponent(it2.component()).getElements())))
    it2.next()
print(it2.count(), pairs)

cmds.curve(n="crv", p=[(0, 0, 0), (1, 0, 0), (2, 0, 0)])
cs = om.MSelectionList(); cs.add("crv"); cdp = om.MDagPath(); cs.getDagPath(0, cdp); cdp.extendToShape()
ci = om.MItGeometry(cdp)
print(ci.count(), ci.positionIndex(), ci.component().apiType() == om.MFn.kCurveCVComponent)
"#,
        &[
            "8 0 0",
            "False True [0]",
            "1 1 [1]",
            "0 0",
            "3 [(2, 2, [2]), (5, 5, [5]), (7, 7, [7])]",
            "3 0 True",
        ],
    );
}

#[test]
fn geometry_iteration() {
    elements();
}
