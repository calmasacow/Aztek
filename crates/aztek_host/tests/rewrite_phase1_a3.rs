//! Phase 1 agent A3: the 1.0 array classes and MFnBase, exercised by behavior rather than by name.
//!
//! Every class here owns its members: the seven arrays report their reference class name and growth increment,
//! grow, insert and copy by the reference's argument order, and take the reference's element, row and scalar
//! mutation overloads. MFnBase answers the type-name and validity queries and the object predicates.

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

fn times() {
    expect(
        r#"
import maya.OpenMaya as om
def tv(t):
    return round(t.value, 3)
a = om.MTimeArray()
print(type(a).__name__, om.MTimeArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(4) is None, a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append(om.MTime(1.0)) is None, a.length(), tv(a[0]))
print(a.insert(om.MTime(0.5), 0) is None, [tv(t) for t in a])
print(a.set(om.MTime(2.0), 1) is None, [tv(t) for t in a])
print(a.remove(0) is None, [tv(t) for t in a])
print(a.setLength(3) is a, a.length(), [tv(t) for t in a])
print(a.copy(om.MTimeArray([om.MTime(7.0), om.MTime(8.0)])) is a, a.length(), [tv(t) for t in a])
print(a.clear() is None, a.length(), list(a.begin()))
c = om.MTimeArray([om.MTime(1.0), om.MTime(2.0), om.MTime(3.0)], 2)
print(c.length(), [tv(t) for t in c])
d = om.MTimeArray(2, om.MTime(5.0))
print(d.length(), [tv(t) for t in d])
e = om.MTimeArray([om.MTime(4.0)])
print(e.length(), [tv(t) for t in e], type(e[0]).__module__, type(e[0]).__name__)
print([tv(t) for t in e.begin()], e.end() == e.cend())
"#,
        &[
            "MTimeArray MTimeArray MTimeArray 0 1",
            "True 4",
            "True 1",
            "True 1 1.0",
            "True [0.5, 1.0]",
            "True [0.5, 2.0]",
            "True [2.0]",
            "True 3 [2.0, 1.0, 1.0]",
            "True 2 [7.0, 8.0]",
            "True 0 []",
            "2 [1.0, 2.0]",
            "2 [5.0, 5.0]",
            "1 [4.0] aztek.OpenAztek MTime",
            "[4.0] True",
        ],
    );
}

fn colors() {
    expect(
        r#"
import maya.OpenMaya as om
def rgba(c):
    return (round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))
a = om.MColorArray()
print(type(a).__name__, om.MColorArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(3) is None, a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append(0.1, 0.2, 0.3) is None, a.append(0.4, 0.5, 0.6, 0.7) is None, a.length())
print([rgba(c) for c in a])
print(a.set(0, 0.9, 0.8, 0.7) is None, rgba(a[0]))
print(a.set([0.5, 0.4, 0.3, 0.2], 1) is None, rgba(a[1]))
rows = [[0.1, 0.2, 0.3, 0.4], [0.5, 0.6, 0.7, 0.8], [0.9, 1.0, 0.0, 0.5]]
print(a.set(rows, 3) is None, a.length(), [rgba(c) for c in a])
print(a.set([[0.25, 0.5, 0.75, 1.0]], 3) is None, a.length(), [rgba(c) for c in a])
print(a.insert(om.MColor(0.0, 0.0, 1.0), 0) is None, a.length(), rgba(a[0]))
print(a.remove(2) is None, a.length())
print(a.copy(om.MColorArray([om.MColor(1.0, 0.5, 0.25)])) is a, a.length(), rgba(a[0]))
b = om.MColorArray(2)
print(b.length(), [rgba(c) for c in b])
c = om.MColorArray([[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]])
print(c.length(), [rgba(x) for x in c])
print(c.setSizeIncrement(0) is None, c.sizeIncrement(), b.sizeIncrement())
"#,
        &[
            "MColorArray MColorArray MColorArray 0 8",
            "True 3",
            "True 0",
            "True True 2",
            "[(0.1, 0.2, 0.3, 1.0), (0.4, 0.5, 0.6, 0.7)]",
            "True (0.9, 0.8, 0.7, 1.0)",
            "True (0.5, 0.4, 0.3, 0.2)",
            "True 3 [(0.1, 0.2, 0.3, 0.4), (0.5, 0.6, 0.7, 0.8), (0.9, 1.0, 0.0, 0.5)]",
            "True 3 [(0.25, 0.5, 0.75, 1.0), (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0)]",
            "True 4 (0.0, 0.0, 1.0, 1.0)",
            "True 3",
            "True 1 (1.0, 0.5, 0.25, 1.0)",
            "2 [(0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0)]",
            "2 [(1.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.0, 1.0)]",
            "True 0 8",
        ],
    );
}

fn points() {
    expect(
        r#"
import maya.OpenMaya as om
def pw(p):
    return (p.x, p.y, p.z, p.w)
a = om.MPointArray()
print(type(a).__name__, om.MPointArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(6) is None, a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append(1.0, 2.0, 3.0) is None, a.append(4.0, 5.0, 6.0, 0.5) is None, a.length())
print([pw(p) for p in a])
print(a.set(0, 9.0, 8.0, 7.0) is None, pw(a[0]))
print(a.set([0.5, 0.25, 0.125, 0.75], 1) is None, pw(a[1]))
print(a.insert(om.MPoint(2.0, 2.0, 2.0), 0) is None, a.length(), pw(a[0]))
print(a.remove(0) is None, a.length())
print(a.setLength(4) is a, a.length(), pw(a[3]))
b = om.MPointArray(2)
print(b.length(), [pw(p) for p in b])
c = om.MPointArray([om.MPoint(1.0, 2.0, 3.0), om.MPoint(4.0, 5.0, 6.0)], 1)
print(c.length(), [pw(p) for p in c])
print(c.copy(a) is c, c.length(), pw(c[0]))
print(type(c.begin()).__name__, pw(next(c.begin())), c.end() == c.cend())
"#,
        &[
            "MPointArray MPointArray MPointArray 0 1",
            "True 6",
            "True 1",
            "True True 2",
            "[(1.0, 2.0, 3.0, 1.0), (4.0, 5.0, 6.0, 0.5)]",
            "True (9.0, 8.0, 7.0, 1.0)",
            "True (0.5, 0.25, 0.125, 0.75)",
            "True 3 (2.0, 2.0, 2.0, 1.0)",
            "True 2",
            "True 4 (0.0, 0.0, 0.0, 1.0)",
            "2 [(0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0)]",
            "1 [(1.0, 2.0, 3.0, 1.0)]",
            "True 4 (9.0, 8.0, 7.0, 1.0)",
            "_ArrayCursor (9.0, 8.0, 7.0, 1.0) True",
        ],
    );
}

fn float_points() {
    expect(
        r#"
import maya.OpenMaya as om
def pw(p):
    return (p.x, p.y, p.z, p.w)
a = om.MFloatPointArray()
print(type(a).__name__, om.MFloatPointArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append(1.5, 2.5, 3.5) is None, a.length(), pw(a[0]))
print(a.set(0, 0.5, 0.25, 0.125, 0.0625) is None, pw(a[0]))
print(a.set([1.0, 2.0, 3.0, 4.0], 0) is None, pw(a[0]))
print(a.insert(om.MFloatPoint(0.5, 0.5, 0.5), 1) is None, a.length(), pw(a[1]))
print(a.remove(0) is None, a.length(), pw(a[0]))
b = om.MFloatPointArray(2)
print(b.length(), [pw(p) for p in b])
print(type(b[0]).__name__, isinstance(b[0], om.MFloatPoint))
c = om.MFloatPointArray([om.MFloatPoint(1.0, 2.0, 3.0)], 1)
print(c.length(), pw(c[0]))
print(c.setLength(3) is c, c.length(), pw(c[2]))
"#,
        &[
            "MFloatPointArray MFloatPointArray MFloatPointArray 0 1",
            "True 1",
            "True 1 (1.5, 2.5, 3.5, 1.0)",
            "True (0.5, 0.25, 0.125, 0.0625)",
            "True (1.0, 2.0, 3.0, 4.0)",
            "True 2 (0.5, 0.5, 0.5, 1.0)",
            "True 1 (0.5, 0.5, 0.5, 1.0)",
            "2 [(0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0)]",
            "MFloatPoint True",
            "1 (1.0, 2.0, 3.0, 1.0)",
            "True 3 (0.0, 0.0, 0.0, 1.0)",
        ],
    );
}

fn vectors() {
    expect(
        r#"
import maya.OpenMaya as om
def xyz(v):
    return (v.x, v.y, v.z)
a = om.MVectorArray()
print(type(a).__name__, om.MVectorArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(4) is None, a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append([1.0, 2.0, 3.0]) is None, a.append(om.MVector(4.0, 5.0, 6.0)) is None, a.length())
print([xyz(v) for v in a])
print(a.set([7.0, 8.0, 9.0], 0) is None, xyz(a[0]))
print(a.insert(om.MVector(0.0, 0.0, 1.0), 1) is None, a.length(), xyz(a[1]))
print(a.remove(0) is None, a.length(), xyz(a[0]))
print(a.setLength(3) is a, a.length(), xyz(a[2]))
b = om.MVectorArray(2)
print(b.length(), [xyz(v) for v in b])
c = om.MVectorArray([om.MVector(1.0, 1.0, 1.0)], 1)
print(c.copy(a) is c, c.length(), xyz(c[0]))
print(type(c.begin()).__name__, c.end() == c.cend(), type(c[0]).__name__)
"#,
        &[
            "MVectorArray MVectorArray MVectorArray 0 1",
            "True 4",
            "True 1",
            "True True 2",
            "[(1.0, 2.0, 3.0), (4.0, 5.0, 6.0)]",
            "True (7.0, 8.0, 9.0)",
            "True 3 (0.0, 0.0, 1.0)",
            "True 2 (0.0, 0.0, 1.0)",
            "True 3 (0.0, 0.0, 0.0)",
            "2 [(0.0, 0.0, 0.0), (0.0, 0.0, 0.0)]",
            "True 3 (0.0, 0.0, 1.0)",
            "_ArrayCursor True MVector",
        ],
    );
}

fn float_vectors() {
    expect(
        r#"
import maya.OpenMaya as om
def xyz(v):
    return (v.x, v.y, v.z)
a = om.MFloatVectorArray()
print(type(a).__name__, om.MFloatVectorArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
print(a.append([1.5, 2.5, 3.5]) is None, a.append(om.MFloatVector(4.5, 5.5, 6.5)) is None, a.length())
print([xyz(v) for v in a])
print(a.set([7.0, 8.0, 9.0], 1) is None, xyz(a[1]))
print(a.insert(om.MFloatVector(0.25, 0.5, 0.75), 0) is None, a.length(), xyz(a[0]))
print(a.remove(2) is None, a.length(), xyz(a[1]))
b = om.MFloatVectorArray(2)
print(b.length(), [xyz(v) for v in b], type(b[0]).__name__)
c = om.MFloatVectorArray([om.MFloatVector(1.0, 1.0, 1.0)])
print(c.length(), xyz(c[0]), c.setLength(2) is c, c.length(), xyz(c[1]))
print(isinstance(c[0], om.MFloatVector))
"#,
        &[
            "MFloatVectorArray MFloatVectorArray MFloatVectorArray 0 1",
            "True 1",
            "True True 2",
            "[(1.5, 2.5, 3.5), (4.5, 5.5, 6.5)]",
            "True (7.0, 8.0, 9.0)",
            "True 3 (0.25, 0.5, 0.75)",
            "True 2 (1.5, 2.5, 3.5)",
            "2 [(0.0, 0.0, 0.0), (0.0, 0.0, 0.0)] MFloatVector",
            "1 (1.0, 1.0, 1.0) True 2 (0.0, 0.0, 0.0)",
            "True",
        ],
    );
}

fn matrices() {
    expect(
        r#"
import maya.OpenMaya as om
a = om.MMatrixArray()
print(type(a).__name__, om.MMatrixArray.className(), a.className(), a.length(), a.sizeIncrement())
print(a.setSizeIncrement(2) is None, a.sizeIncrement())
print(a.setSizeIncrement(0) is None, a.sizeIncrement())
one = om.MMatrix()
two = om.MMatrix(); two.setElement(0, 0, 2.0)
print(a.append(one) is None, a.append(two) is None, a.length())
print(a[0](0, 0), a[1](0, 0), type(a[0]).__name__)
print(a.set(om.MMatrix(), 1) is None, a[1](0, 0))
print(a.insert(two, 0) is None, a.length(), a[0](0, 0))
print(a.remove(0) is None, a.length(), a[0](0, 0))
print(a.setLength(3) is a, a.length(), a[2](0, 0))
b = om.MMatrixArray(2)
print(b.length(), [m(0, 0) for m in b])
c = om.MMatrixArray([two], 1)
print(c.length(), c[0](0, 0), c.copy(a) is c, c.length())
print(type(c.begin()).__name__, c.end() == c.cend())
"#,
        &[
            "MMatrixArray MMatrixArray MMatrixArray 0 8",
            "True 2",
            "True 0",
            "True True 2",
            "1.0 2.0 MMatrix",
            "True 1.0",
            "True 3 2.0",
            "True 2 1.0",
            "True 3 1.0",
            "2 [1.0, 1.0]",
            "1 2.0 True 3",
            "_ArrayCursor True",
        ],
    );
}

fn fn_base_types() {
    expect(
        r#"
import maya.OpenMaya as om
print(om.MFnBase.className(), om.MFnDependencyNode.className())
print(om.MFnBase.isValid(om.MFn.kTransform), om.MFnBase.isValid(om.MFn.kInvalid), om.MFnBase.isValid(om.MFn.kShape))
print(om.MFnBase.typeString(om.MFn.kTransform), om.MFnBase.typeString(om.MFn.kMesh), om.MFnBase.typeString(om.MFn.kNurbsCurve))
print(om.MFnBase.typeString(om.MFn.kDagNode), om.MFnBase.typeString(om.MFn.kDependencyNode), om.MFnBase.typeString(om.MFn.kPlugin))
print(om.MFnBase.typeString(om.MFn.kInvalid), om.MFnBase.typeString(om.MFn.kBase), om.MFnBase.typeString(123456))
print(om.MFnBase.typeString(om.MFn.kComponent), om.MFnBase.typeString(om.MFn.kAttribute3Double))
empty = om.MFnBase()
print(empty.isValid(om.MFn.kTransform), empty.typeString(om.MFn.kTransform), empty.type(), empty.object().isNull())
print(empty.hasObj(om.MObject()), empty.hasObj(om.MFn.kBase))
st = om.MStatus()
print(empty.object(st).isNull(), st.statusCode() == om.MStatus.kFailure)
"#,
        &[
            "MFnBase MFnDependencyNode",
            "True False True",
            "transform mesh nurbsCurve",
            "dagNode dependencyNode plugin",
            "invalid base unknown",
            "component attribute3Double",
            "True transform 0 True",
            "False False",
            "True True",
        ],
    );
}

fn fn_base_objects() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
name = cmds.createNode("transform")
sel = om.MSelectionList(); sel.add(name)
obj = om.MObject(); sel.getDependNode(0, obj)
fn = om.MFnDependencyNode(obj)
print(fn.type() == om.MFn.kTransform, fn.typeString(fn.type()), fn.isValid(fn.type()))
print(fn.hasObj(obj), fn.hasObj(om.MObject()), fn.hasObj(om.MFn.kTransform), fn.hasObj(om.MFn.kMesh))
print(fn.object() == obj, fn.object().isNull())
same = om.MFnDependencyNode()
print(same.hasObj(obj), same.object().isNull())
st = om.MStatus()
print(fn.object(st) == obj, st.statusCode() == om.MStatus.kSuccess)
print(om.MFnBase.typeString(om.MFn.kCamera) == "camera", om.MFnBase.isValid(om.MFn.kLast))
"#,
        &[
            "True transform True",
            "True False True False",
            "True False",
            "True True",
            "True True",
            "True True",
        ],
    );
}

fn surface_audit() {
    expect(
        r#"
import maya.OpenMaya as om
expected = {
    "MTimeArray": "set setLength length remove insert append clear setSizeIncrement sizeIncrement get begin end cbegin cend copy className",
    "MColorArray": "set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MFloatPointArray": "set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MFloatVectorArray": "set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MMatrixArray": "set setLength length remove insert append copy clear setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MPointArray": "set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MVectorArray": "set setLength length remove insert append copy clear get setSizeIncrement sizeIncrement begin end cbegin cend className",
    "MFnBase": "type hasObj object setObject className typeString isValid",
}
missing = []
for cls, names in expected.items():
    for name in names.split():
        if not hasattr(getattr(om, cls), name):
            missing.append(cls + "." + name)
print(len(missing), missing)
own = [om.MTimeArray([om.MTime(1.0)]), om.MColorArray(), om.MFloatPointArray(), om.MFloatVectorArray(),
       om.MMatrixArray(), om.MPointArray(), om.MVectorArray(), om.MFnBase()]
foreign = [c.__module__ + "." + c.__name__ for x in own for c in type(x).__mro__ if c.__module__.startswith("aztek.api")]
print(om.MTimeArray([om.MTime(1.0)]).__class__.__mro__[1].__module__, foreign)
"#,
        &["0 []", "builtins []"],
    );
}

#[test]
fn rewrite_phase1_a3() {
    aztek_init();
    times();
    colors();
    points();
    float_points();
    vectors();
    float_vectors();
    matrices();
    fn_base_types();
    fn_base_objects();
    surface_audit();
}
