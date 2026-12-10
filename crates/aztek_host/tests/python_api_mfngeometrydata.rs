//! The Python API 1.0 geometry data: matrix, object groups and component tags on geometry taken from a mesh.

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

fn matrix_members() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
dn = om.MFnDependencyNode(dp.node())
g = om.MFnGeometryData(dn.findPlug("outMesh").asMObject())
print(g.type() == om.MFn.kGeometryData, g.type())
print(g.matrixIsIdentity(), g.matrixIsNotIdentity())
m = om.MMatrix()
print(g.getMatrix(m) is g, [round(x, 4) for x in m])
t = om.MMatrix(); t.setElement(3, 0, 4.0); t.setElement(3, 1, 5.0)
print(g.setMatrix(t) is g, g.matrixIsIdentity(), g.matrixIsNotIdentity())
out = om.MMatrix(); g.getMatrix(out)
print(round(out(3, 0), 4), round(out(3, 1), 4))
g.setMatrix(om.MMatrix())
print(g.matrixIsIdentity())
"#,
        &[
            "True 711",
            "True False",
            "True [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "True False True",
            "4.0 5.0",
            "True",
        ],
    );
}

fn object_group_members() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
dn = om.MFnDependencyNode(dp.node())
cmds.componentTag("boxShape.f[0:1]", cr=True, ntn="top")
g = om.MFnGeometryData(dn.findPlug("outMesh").asMObject())
print(g.objectGroupCount(), g.hasObjectGroup(3), g.objectGroup(0), g.objectGroupSubsetState(3))
print(g.addObjectGroup(3) is g, g.hasObjectGroup(3), g.objectGroupCount(), g.objectGroup(0))
print(g.addObjectGroup(9) is g, g.objectGroupCount(), g.objectGroup(1))
print(g.objectGroupSubsetState(3), g.objectGroupSubsetState(9), g.objectGroupSubsetState(99))
top = g.componentTagContents("top")
print(g.setObjectGroupComponent(3, top) is g, g.objectGroupSubsetState(3))
print(g.objectGroupComponent(0).apiType() == om.MFn.kMeshPolygonComponent)
print(g.objectGroupType(0) == om.MFn.kMeshPolygonComponent)
print(g.changeObjectGroupId(3, 5) is g, g.hasObjectGroup(3), g.hasObjectGroup(5), g.objectGroup(0))
print(g.removeObjectGroupComponent(5, top) is g, g.objectGroupSubsetState(5))
print(g.removeObjectGroup(5) is g, g.hasObjectGroup(5), g.objectGroupCount())
try:
    g.objectGroupType(0)
    print("no failure")
except RuntimeError:
    print("no element")
"#,
        &[
            "0 False 0 0",
            "True True 1 3",
            "True 2 9",
            "1 1 0",
            "True 3",
            "True",
            "True",
            "True False True 5",
            "True 1",
            "True False 1",
            "no element",
        ],
    );
}

fn component_tag_members() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
dn = om.MFnDependencyNode(dp.node())
cmds.componentTag("boxShape.f[0:1]", cr=True, ntn="top")
cmds.componentTag("boxShape.vtx[0:3]", cr=True, ntn="front")
g = om.MFnGeometryData(dn.findPlug("outMesh").asMObject())
keys = []
print(g.componentTags(keys) is None, "top" in keys, "front" in keys)
print(len(g.componentTags()), g.hasComponentTag("top"), g.hasComponentTag("nope"))
print(g.addComponentTag("tag1") is g, g.hasComponentTag("tag1"))
print(g.componentTagCategory("tag1"), g.componentTagType("tag1") == om.MFn.kMeshVertComponent)
print(g.componentTagExpressionSubsetState("tag1"), g.componentTagContents("tag1").isNull())
top = g.componentTagContents("top")
print(g.componentTagType("top") == om.MFn.kMeshPolygonComponent, g.componentTagCategory("top"))
print(g.componentTagExpressionSubsetState("top"), g.componentTagExpressionSubsetState("tag1+top"))
print(g.setComponentTagContents("tag1", top) is g, g.componentTagCategory("tag1"))
print(g.componentTagType("tag1") == om.MFn.kMeshPolygonComponent, g.componentTagExpressionSubsetState("tag1"))
prod = g.resolveComponentTagExpression("tag1")
print(prod.apiType() == om.MFn.kMeshPolygonComponent)
print(g.renameComponentTag("tag1", "tag2") is g, g.hasComponentTag("tag1"), g.hasComponentTag("tag2"))
print(g.removeComponentTag("tag2") is g, g.hasComponentTag("tag2"))
try:
    g.removeComponentTag("tag2")
    print("no failure")
except RuntimeError:
    print("missing")
"#,
        &[
            "True True True",
            "2 True False",
            "True True",
            "1 True",
            "1 True",
            "True 4",
            "3 3",
            "True 4",
            "True 3",
            "True",
            "True False True",
            "True False",
            "missing",
        ],
    );
}

fn standalone_data() {
    fresh();
    expect(
        r#"
cmds.polyCube(n="second")
sel = om.MSelectionList(); sel.add("second"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
dn = om.MFnDependencyNode(dp.node())
g = om.MFnGeometryData(dn.findPlug("outMesh").asMObject())
print(g.type() == om.MFn.kGeometryData, g.matrixIsIdentity(), g.objectGroupCount())
print(g.addComponentTag("made") is g, g.hasComponentTag("made"), g.componentTagCategory("made"))
ids = om.MIntArray([1, 2, 3])
fn = om.MFnSingleIndexedComponent(); c = fn.create(om.MFn.kMeshVertComponent); fn.addElements([1, 2, 3])
print(g.setComponentTagContents("made", c) is g, g.componentTagCategory("made"), g.componentTagExpressionSubsetState("made"))
back = g.componentTagContents("made")
print(back.apiType() == om.MFn.kMeshVertComponent, g.componentTagType("made") == om.MFn.kMeshVertComponent)
g.addObjectGroup(4)
print(g.hasObjectGroup(4), g.objectGroup(0), g.objectGroupSubsetState(4))
"#,
        &[
            "True True 0",
            "True True 1",
            "True 2 3",
            "True True",
            "True 4 1",
        ],
    );
}

fn rejects_other_data() {
    fresh();
    expect(
        r#"
failed = False
try:
    om.MFnGeometryData(om.MObject())
except RuntimeError:
    failed = True
print(failed)
"#,
        &["True"],
    );
}

#[test]
fn geometry_data_python1() {
    matrix_members();
    object_group_members();
    component_tag_members();
    standalone_data();
    rejects_other_data();
}

