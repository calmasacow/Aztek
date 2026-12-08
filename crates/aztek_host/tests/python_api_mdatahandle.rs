//! maya.OpenMaya.MDataHandle: the typed reads, writes and data identity a compute sees.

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
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaMPx as mpx\ncmds.newScene()", &[]);
}

fn handles() {
    let dir = std::env::temp_dir().join(format!("aztek_mdatahandle_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("handleProbeV1.py"),
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx


class Probe(mpx.MPxNode):
    inFloat = om.MObject()
    inInt = om.MObject()
    inBool = om.MObject()
    inVec = om.MObject()
    inText = om.MObject()
    outFloat = om.MObject()

    def __init__(self):
        mpx.MPxNode.__init__(self)

    def compute(self, plug, data):
        h = data.inputValue(Probe.inFloat)
        print("kind", h.type() == om.MFnData.kNumeric, h.numericType() == om.MFnNumericData.kDouble, h.typeId().id())
        print("addr", h.asAddr(), h.acceptedTypeIds([]))
        print("pairs", h.asDouble2(), h.asFloat2(), h.asInt2(), h.asLong2(), h.asShort2())
        print("quads", h.asDouble4(), h.asLong3(), h.asUChar())
        print("attr", om.MFnAttribute(h.attribute()).name(), h.datablock() is data, h.geometryTransformMatrix()[0])
        print("nurbs", h.asNurbsCurve().isNull(), h.asNurbsCurveTransformed().isNull(), h.asNurbsSurface().isNull(), h.asNurbsSurfaceTransformed().isNull(), h.asSubdSurface().isNull(), h.asSubdSurfaceTransformed().isNull())

        v = data.inputValue(Probe.inVec)
        print("vec", v.asDouble2(), v.asFloat2(), v.asInt2(), v.asLong3(), v.asDouble4(), v.type() == om.MFnData.kNumeric, v.numericType() == om.MFnNumericData.k3Double)
        i = data.inputValue(Probe.inInt)
        print("int", i.asUChar(), i.asGenericInt(), i.type() == om.MFnData.kNumeric, i.numericType() == om.MFnNumericData.kLong)
        b = data.inputValue(Probe.inBool)
        print("bool", b.asGenericBool(), b.type() == om.MFnData.kNumeric, b.numericType() == om.MFnNumericData.kBoolean)
        s = data.inputValue(Probe.inText)
        print("text", s.asString(), s.type() == om.MFnData.kString)

        u = om.MScriptUtil(); u.createFromInt(1); p = u.asBoolPtr()
        w = om.MScriptUtil(); w.createFromInt(1); q = w.asBoolPtr()
        print("generic", h.isGeneric(p, q), om.MScriptUtil.getBool(p), om.MScriptUtil.getBool(q))
        print("genericValues", h.asGenericDouble(), h.asGenericFloat(), h.asGenericInt(), h.asGenericInt64(), h.asGenericShort(), h.asGenericChar())
        print("className", om.MDataHandle.className(), h.asFalloffFunction())
        assigned = data.outputValue(Probe.outFloat)
        assigned.assign(h)
        print("assign", assigned.asDouble())

        out = data.outputValue(Probe.outFloat)
        out.setGenericDouble(2.5, True)
        print("setGeneric", out.asGenericDouble(), out.asDouble())
        out.setGenericFloat(3.5, True)
        print("setGenericFloat", out.asDouble())
        out.setGenericBool(True, True)
        print("setGenericBool", out.asGenericBool())
        out.setGenericChar(65, True)
        print("setGenericChar", out.asGenericChar())
        out.setGenericShort(66, True)
        out.setGenericInt(67, True)
        out.setGenericInt64(68, True)
        out.set(1, 2)
        print("set2", out.asDouble2())
        out.set(1, 2, 3)
        print("set3", out.asInt3())
        out.set(1, 2, 3, 4)
        print("set4", out.asDouble4())
        out.set(4.5)
        print("set1", out.asDouble())
        out.set2Short(5, 6)
        print("set2Short", out.asDouble2())
        out.set2Int(7, 8)
        print("set2Int", out.asDouble2())
        out.set2Float(9, 10)
        print("set2Float", out.asDouble2())
        out.set2Double(11, 12)
        print("set2Double", out.asDouble2())
        out.set4Double(13, 14, 15, 16)
        print("set4Double", out.asDouble4())
        out.copyWritable(h)
        data.setClean(plug)


def nodeCreator():
    return mpx.asMPxPtr(Probe())


def nodeInit():
    n = om.MFnNumericAttribute()
    Probe.inFloat = n.create("inFloat", "if", om.MFnNumericData.kDouble, 4.0)
    Probe.addAttribute(Probe.inFloat)
    Probe.inInt = n.create("inInt", "ii", om.MFnNumericData.kLong, 300)
    Probe.addAttribute(Probe.inInt)
    Probe.inBool = n.create("inBool", "ib", om.MFnNumericData.kBoolean, True)
    Probe.addAttribute(Probe.inBool)
    Probe.inVec = n.create("inVec", "iv", om.MFnNumericData.k3Double, [2.5, 3.5, 4.5])
    Probe.addAttribute(Probe.inVec)
    t = om.MFnTypedAttribute()
    Probe.inText = t.create("inText", "it", om.MFnData.kString, "hello")
    Probe.addAttribute(Probe.inText)
    Probe.outFloat = n.create("outFloat", "of", om.MFnNumericData.kDouble, 0.0)
    n.setWritable(False)
    n.setStorable(False)
    Probe.addAttribute(Probe.outFloat)
    for a in (Probe.inFloat, Probe.inInt, Probe.inBool, Probe.inVec, Probe.inText):
        Probe.attributeAffects(a, Probe.outFloat)


def initializePlugin(mobject):
    p = mpx.MFnPlugin(mobject, "Probe", "1.0", "Any")
    p.registerNode("handleProbe", om.MTypeId(0x87050), nodeCreator, nodeInit)


def uninitializePlugin(mobject):
    p = mpx.MFnPlugin(mobject)
    p.deregisterNode(om.MTypeId(0x87050))
"#,
    )
    .unwrap();
    let dirs = dir.to_str().unwrap().replace('\\', "/");
    fresh();
    expect(
        &format!(
            r#"
import os
os.environ["AZTEK_PLUG_IN_PATH"] = "{dirs}"
doc = "isNumeric isGeneric numericType type typeId acceptedTypeIds data copy copyWritable attribute setClean asBool asChar asUChar asShort asLong asInt asInt64 asAddr asFloat asDouble asDistance asAngle asTime asShort2 asLong2 asInt2 asFloat2 asDouble2 asShort3 asLong3 asInt3 asFloat3 asDouble3 asDouble4 asVector asFloatVector asMatrix asFloatMatrix asString asNurbsCurve asNurbsSurface asMesh asSubdSurface asNurbsCurveTransformed asNurbsSurfaceTransformed asMeshTransformed asSubdSurfaceTransformed geometryTransformMatrix asPluginData set setBool setChar setShort setInt setInt64 setFloat setDouble setMMatrix setMFloatMatrix setMVector setMFloatVector setMDistance setMAngle setMTime set2Short set2Int set2Float set2Double set3Short set3Int set3Float set3Double set4Double setString setMObject setMPxData asGenericBool asGenericChar asGenericDouble asGenericFloat asGenericShort asGenericInt asGenericInt64 setGenericBool setGenericChar setGenericDouble setGenericFloat setGenericShort setGenericInt setGenericInt64 child datablock className".split()
print(all(hasattr(om.MDataHandle, n) for n in doc), [n for n in doc if not hasattr(om.MDataHandle, n)])
print(cmds.loadPlugin("handleProbeV1"))
n = cmds.createNode("handleProbe")
cmds.setAttr(n + ".inFloat", 8.0)
cmds.setAttr(n + ".inInt", 300)
cmds.setAttr(n + ".inBool", True)
cmds.setAttr(n + ".inVec", 2.5, 3.5, 4.5)
cmds.setAttr(n + ".inText", "hello", type="string")
print(cmds.getAttr(n + ".outFloat"))
cmds.delete(n)
"#
        ),
        &[
            "True []",
            "['handleProbeV1']",
            "kind True True 0",
            "addr 0 []",
            "pairs (8.0, 0.0) (8.0, 0.0) (8, 0) (8, 0) (8, 0)",
            "quads (8.0, 0.0, 0.0, 0.0) (8, 0, 0) 8",
            "attr inFloat True 1.0",
            "nurbs True True True True True True",
            "vec (2.5, 3.5) (2.5, 3.5) (2, 3) (2, 3, 4) (2.5, 3.5, 4.5, 0.0) True True",
            "int 44 300 True True",
            "bool True True True",
            "text hello True",
            "generic False False False",
            "genericValues 8.0 8.0 8 8 8 8",
            "className MDataHandle 0",
            "assign 8.0",
            "setGeneric 2.5 2.5",
            "setGenericFloat 3.5",
            "setGenericBool True",
            "setGenericChar 65",
            "set2 (1.0, 2.0)",
            "set3 (1, 2, 3)",
            "set4 (1.0, 2.0, 3.0, 4.0)",
            "set1 4.5",
            "set2Short (5.0, 6.0)",
            "set2Int (7.0, 8.0)",
            "set2Float (9.0, 10.0)",
            "set2Double (11.0, 12.0)",
            "set4Double (13.0, 14.0, 15.0, 16.0)",
            "8.0",
        ],
    );
}

#[test]
fn python_api_mdatahandle() {
    aztek_init();
    handles();
}
