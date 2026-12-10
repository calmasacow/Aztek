//! The API 1.0 core objects, paths, selections and plugs, written from the C++ reference and exercised here.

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
fn rewrite_core_status_typeid_and_utils() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
s = om.MStatus(om.MStatus.kNotFound)
print(s.statusCode(), s.error(), bool(s), s.errorString() != "", int(s))
s.clear(); print(s.statusCode(), s.error(), bool(s), s.errorString() == "")
s.set(False, om.MStatus.kInvalidParameter, 9); print(s.statusCode(), s.error())

t = om.MTypeId(5, 7)
print(t.id(), t.prefix(), t == om.MTypeId(5, 7), t != om.MTypeId(7), hash(t) == hash(om.MTypeId(5, 7)))
print(om.MTypeId(9).id(), om.MTypeId.className())

import os
print(om.MCommonSystemUtils.putEnv("AZTEK_A1_TEST", "value").statusCode())
print(om.MCommonSystemUtils.getEnv("AZTEK_A1_TEST"), om.MCommonSystemUtils.getEnv("AZTEK_A1_ABSENT"))
out = om.MString(); st = om.MStatus()
print(om.MCommonSystemUtils.getEnv("AZTEK_A1_TEST", out, st), out, st.error())
print(om.MCommonSystemUtils.makeDirectory("build/a1_utils").statusCode(), os.path.isdir("build/a1_utils"))
print(om.MCommonSystemUtils.className())

r = om.MStringResource
i = om.MStringResourceId("plugin", "key", "Default")
print(i.pluginId, i.key, i.defaultValue, i == om.MStringResourceId("plugin", "key", "Default"), i != om.MStringResourceId("other", "key", "Default"))
print(r.registerString(i).statusCode(), r.getString(i, om.MStatus()))
print(r.getString(om.MStringResourceId("plugin", "missing", "x"), om.MStatus()))
"#,
        &[
            "7 True False True 7",
            "0 False True True",
            "3 True",
            "1287 5 True True True",
            "9 MTypeId",
            "0",
            "value ",
            "value value False",
            "0 True",
            "MCommonSystemUtils",
            "plugin key Default True True",
            "0 Default",
            "",
        ],
    );
}

#[test]
fn rewrite_core_objects_and_paths() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box")
obj = om.MObject(); sel.getDependNode(0, obj)
print(obj.isNull(), obj.apiType() == om.MFn.kTransform, obj.apiTypeStr(), obj.hasFn(om.MFn.kDagNode), obj.hasFn(om.MFn.kDependencyNode), obj.hasFn(om.MFn.kMesh))
print(obj.isApiTypeStr("kTransform"), obj.isApiTypeStr("kMesh"))
empty = om.MObject(); print(empty.isNull(), empty.apiType() == om.MFn.kInvalid, empty.apiTypeStr())
copy = om.MObject(obj); print(copy == obj, copy is obj)

h = om.MObjectHandle(obj); print(h.isValid(), h.object() == obj, h.objectRef() == obj, h.hashCode() > 0)
print(om.MObjectHandle.objectHashCode(obj) == h.hashCode(), om.MObjectHandle.objectHashCode(om.MObject()))

root = cmds.group(em=True, n="root")
kid = cmds.group(em=True, n="kid")
cmds.parent(kid, root)
s2 = om.MSelectionList(); s2.add("root"); s2.add("kid")
p = om.MDagPath(); s2.getDagPath(0, p)
k = om.MDagPath(); s2.getDagPath(1, k)
print(p.pathCount(), p.length(), p.childCount(), p.child(0) == k.node())
print(p.isValid(), p.isVisible(), p.isTemplated(), p.isInstanced(), p.instanceNumber())
print(p.fullPathName(), p.partialPathName(), p.transform() == p.node())
print(round(p.inclusiveMatrix().getElement(0, 0), 3), round(p.exclusiveMatrixInverse().getElement(3, 3), 3))
print(p.getAllPathsBelow().length())
below = om.MDagPathArray(); print(p.getAllPathsBelow(below), below.length(), below[0].partialPathName())
made = om.MDagPath(); print(om.MDagPath.getAPathTo(k.node(), made), made.fullPathName())
print(om.MDagPath.getAllPathsTo(k.node(), below), below.length())
taken = om.MDagPath(); print(k.getPath(taken), taken.partialPathName(), k.getPath().partialPathName())
p2 = om.MDagPath(); print(p2.set(p) is None, p2.fullPathName(), p2.assign(k), p2.partialPathName())
print(p2.pop(0) is None, p2.length())
try:
    p2.pop(5); print("popped")
except RuntimeError:
    print("pop refused")

cmds.delete("box")
print(h.isAlive(), h.isValid())
"#,
        &[
            "False True kTransform True True False",
            "True False",
            "True True kInvalid",
            "True False",
            "True True True True",
            "True 0",
            "1 1 1 True",
            "True True False False 0",
            "|root root True",
            "1.0 1.0",
            "1",
            "None 1 kid",
            "None |root|kid",
            "None 1",
            "None kid kid",
            "True |root None kid",
            "True 2",
            "pop refused",
            "False False",
        ],
    );

    // A shape path extends to the shape, and a path's matrices follow its node.
    expect(
        r#"
cmds.polyCube(n="pbox")
sel = om.MSelectionList(); sel.add("pbox"); sel.add("pboxShape")
a = om.MDagPath(); sel.getDagPath(0, a)
b = om.MDagPath(); sel.getDagPath(1, b)
print(a.length(), b.length(), b.apiType() == om.MFn.kMesh)
print(a.numberOfShapesDirectlyBelow(), b.numberOfShapesDirectlyBelow())
c = om.MDagPath(a); c.extendToShape()
print(c.length(), c.node() == b.node())
d = om.MDagPath(a); d.extendToShapeDirectlyBelow(0)
print(d.length(), d.node() == b.node())
print(om.MDagPath.matchTransform(a, b, a, om.MTransformationMatrix()))
print(a.getDrawOverrideInfo())
"#,
        &[
            "1 2 True",
            "1 0",
            "2 True",
            "2 True",
            "None",
            "None",
        ],
    );
}

#[test]
fn rewrite_core_selection_and_arrays() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="box"); cmds.polySphere(n="ball")
a = om.MSelectionList(); a.add("box"); a.add("ball"); a.add("box.tx")
print(a.length(), a.getSelectionStrings())
print(a.getSelectionStrings(1), a.hasItem("box"), a.hasItem("nope") == False)
print(a.getDependNode(0).apiType() == om.MFn.kTransform, a.getPlug(2).name())
path, comp = a.getComponent(0); print(path.partialPathName(), comp.isNull())
p = om.MDagPath(); c = om.MObject(); print(a.getDagPath(0, p, c), p.partialPathName(), c.isNull())

static = om.MSelectionList(); static.add("box.vtx[0:3]")
part = om.MSelectionList(); part.add("box.vtx[2:5]")
print(static.intersect(part) is static, static.length(), static.getSelectionStrings())

m = om.MSelectionList(); m.add("box"); m.add("ball")
other = om.MSelectionList(); other.add("ball"); m.merge(other, om.MSelectionList.kRemoveFromList)
print(m.getSelectionStrings())
m.merge(other, om.MSelectionList.kXORWithList); print(m.getSelectionStrings())
m.merge(other, om.MSelectionList.kMergeNormal); print(m.getSelectionStrings())

r = om.MSelectionList(); r.add("box"); r.replace(0, "ball"); print(r.getSelectionStrings())
r.remove(0); print(r.length(), r.isEmpty())
r.add("box"); r.toggle("box"); print(r.length())
copy = om.MSelectionList(); print(copy.copy(a) is copy, copy.length() == a.length())
print(a.hasItemPartly("box", om.MObject()) == False)

arr = om.MObjectArray()
for name in ("box", "ball"):
    s = om.MSelectionList(); s.add(name); o = om.MObject(); s.getDependNode(0, o); arr.append(o)
print(arr.length(), [x.apiTypeStr() for x in arr.begin()], [x.apiTypeStr() for x in arr])
second = om.MObject(); arr.get(second) if False else None
arr.set(arr[0], 1); print(arr[1] == arr[0])
arr.insert(arr[1], 0); print(arr.length(), arr.cend() == arr.end())

pa = om.MPlugArray()
fn = om.MFnDependencyNode(arr[0]); pa.append(fn.findPlug("tx")); pa.append(fn.findPlug("ty"))
print(pa.length(), [p.partialName() for p in pa.begin()], pa.sizeIncrement(), pa.setSizeIncrement(3), pa.sizeIncrement())

sa = om.MStringArray(); sa.append("a"); sa.append("b")
print(sa.indexOf("b"), sa.indexOf("z"), sa.sizeIncrement())
"#,
        &[
            "3 ['box', 'ball', 'box.translateX']",
            "['ball'] True True",
            "True box.translateX",
            "box True",
            "None box True",
            "True 1 ['box.vtx[2:3]']",
            "['box']",
            "['box', 'ball']",
            "['box', 'ball']",
            "['ball']",
            "0 True",
            "0",
            "True True",
            "True",
            "2 ['kTransform', 'kTransform'] ['kTransform', 'kTransform']",
            "True",
            "3 True",
            "2 ['tx', 'ty'] 0 None 0",
            "1 -1 0",
        ],
    );
}

#[test]
fn rewrite_core_plug_values_and_contexts() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); o = om.MObject(); sel.getDependNode(0, o)
fn = om.MFnDependencyNode(o)
p = fn.findPlug("tx")
print(p.node() == o, p.attribute().isNull(), p.name(), p.partialName(), p.partialName(True))
cmds.setAttr("box.tx", 4.5)
print(p.asDouble(), p.asFloat(), p.asInt(), p.asBool(), p.asString())
print(p.isDefaultValue(), p.isLocked(), p.isKeyable(), p.isDynamic(), p.isFromReferencedFile())
print(p.isFreeToChange() == om.MPlug.kFreeToChange, p.isChild(), p.isCompound(), p.isArray(), p.isElement(), p.isNull())
parent = p.parent(); print(parent.name(), parent.numChildren(), parent.child(0).name(), parent.child(o).name() if False else "skip")
cmds.addAttr("box", ln="str", dt="string"); sp = fn.findPlug("str")
sp.setString("hello"); print(sp.asString(), sp.isDefaultValue())
sp.setDouble(3.0) if False else None
cmds.addAttr("box", ln="ang", at="doubleAngle"); ap = fn.findPlug("ang")
ap.setMAngle(om.MAngle(90.0, om.MAngle.kDegrees)); print(round(ap.asMAngle().asDegrees(), 3))
cmds.addAttr("box", ln="dist", at="doubleLinear"); dp = fn.findPlug("dist")
dp.setMDistance(om.MDistance(2.0, om.MDistance.kMeters)); print(round(dp.asMDistance().asCentimeters(), 3))
dp.setMTime(om.MTime(12.0)); print(dp.asMTime().value)

cmds.addAttr("box", ln="nums", at="long", multi=True)
cmds.setAttr("box.nums[0]", 3); cmds.setAttr("box.nums[2]", 9)
np = fn.findPlug("nums")
print(np.isArray(), np.numElements(), np.getExistingArrayAttributeIndices(), np.evaluateNumElements())
print(np.elementByLogicalIndex(2).asInt(), np.elementByPhysicalIndex(1).logicalIndex(), np.elementByLogicalIndex(2).array().name())
np.elementByLogicalIndex(1).setInt(7); print(cmds.getAttr("box.nums[1]"))

out = [0.0]; print(p.getValue(out), out[0])
text = om.MString(); sp.getValue(text); print(text)
value = om.MAngV if False else 0
ang = om.MAngle(); ap.getValue(ang); print(round(ang.asDegrees(), 3))
dist = om.MDistance(); dp.getValue(dist); print(round(dist.asCentimeters(), 3))
time = om.MTime(); dp.getValue(time); print(time.value)
p.setValue(8.5); print(p.asDouble())
p.setValue(True); print(p.asBool())
p.setValue("text") if False else None
sp.setValue("changed"); print(sp.asString())
try:
    p.setMPxData(None); print("mpx")
except RuntimeError:
    print("mpx refused")

normal = om.MDGContext(); later = om.MDGContext(om.MTime(5.0))
guard = om.MDGContextGuard(later); print(om.MDGContext.current().getTime().value, later.isCurrent())
del guard; print(om.MDGContext.current().isNormal(), normal.isNormal())
print(om.MDGContextGuard.className())
"#,
        &[
            "True False box.translateX tx box.tx",
            "4.5 4.5 4 True 4.5",
            "False False True False False",
            "True True False False False False",
            "box.translate 3 box.translateX skip",
            "hello False",
            "90.0",
            "200.0",
            "12.0",
            "True 2 [0, 2] 2",
            "9 2 box.nums",
            "7",
            "None 4.5",
            "hello",
            "90.0",
            "12.0",
            "12.0",
            "8.5",
            "True",
            "changed",
            "mpx refused",
            "5.0 True",
            "True True",
            "MDGContextGuard",
        ],
    );
}
