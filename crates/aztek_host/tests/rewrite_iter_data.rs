//! Python API 1.0 rewrite, Agent 3: the data handle, array handle and data block, written to check every documented
//! accessor form of the from-scratch classes in om1_iter_ext.py.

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

#[test]
fn rewrite_iter_data() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
block = om.MDataBlock({"n": 2.5, "i": 7, "b": True, "s": "hi", "v": [1.0, 2.0, 3.0],
                       "mat": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 4, 5, 6, 1],
                       "arr": [[0, 1.0], [2, 3.0]]}, {}, {}, om.MTime())
print(om.MDataBlock.className(), om.MDataHandle.className(), om.MArrayDataHandle.className(), om.MArrayDataBuilder.className())
h = block.inputValue("n")
print(h.asDouble(), h.asFloat(), h.asInt(), h.asBool(), h.isNumeric(), h.numericType() == om.MFnNumericData.kDouble, h.type() == om.MFnData.kNumeric, h.typeId().id())
print(round(h.asDistance().asCentimeters(), 4), round(h.asAngle().asRadians(), 4), h.asTime().value)
print(h.asShort2(), h.asLong2(), h.asInt2(), h.asFloat2(), h.asDouble2())
print(h.asShort3(), h.asLong3(), h.asInt3(), h.asFloat3(), h.asDouble3(), h.asDouble4())
print(tuple(h.asVector()), tuple(h.asFloatVector()), h.asMatrix()[0][0], h.asFloatMatrix()[0][0])
print(h.datablock() is block, h.acceptedTypeIds([]), h.asAddr(), om.MFnAttribute(h.attribute()).name())
print(h.asNurbsCurve().isNull(), h.asMesh().isNull(), h.asPluginData() is None)
print(block.inputValue("i").numericType() == om.MFnNumericData.kLong, block.inputValue("b").numericType() == om.MFnNumericData.kBoolean)
print(block.inputValue("s").type() == om.MFnData.kString, block.inputValue("s").asString())
vec = block.inputValue("v"); print(vec.numericType() == om.MFnNumericData.k3Double, vec.asDouble3(), tuple(vec.asVector()))
mat = block.inputValue("mat"); print(mat.type() == om.MFnData.kMatrix, mat.asMatrix()(3, 0), mat.asMatrix()(3, 1), mat.asMatrix()(3, 2))
print(block.isClean("n"), block.setClean("n") is block, block.isClean("n"), block.isClean("x"))
print(block.context().isNormal(), type(block.context()).__module__)
ctx = om.MDGContext(om.MTime(8.0))
print(block.setContext(ctx) is block, block.context().getTime().value, block.context().isNormal())
block.setContext(om.MDGContext())
w = block.outputValue("n")
print(w.setDouble(3.5) is None, w.asDouble(), block.inputValue("n").asDouble())
print(w.set(1, 2) is None, w.asDouble2())
print(w.set(1, 2, 3) is None, w.asDouble3())
print(w.set(1, 2, 3, 4) is None, w.asDouble4())
print(w.set(9.0) is None, w.asDouble(), w.set(True) is None, w.asBool(), w.set("x") is None, w.asString())
print(w.setBool(False) is None, w.asBool(), w.setChar(65) is None, w.asChar(), w.setShort(2) is None, w.asShort(), w.setInt(3) is None, w.setInt64(4) is None, w.asInt64())
print(w.setFloat(1.5) is None, w.asFloat(), w.setString("abc") is None, w.asString())
print(w.set2Short(1, 2) is None, w.asShort2(), w.set2Int(1, 2) is None, w.asInt2())
print(w.set2Float(1, 2) is None, w.asFloat2(), w.set2Double(1, 2) is None, w.asDouble2())
print(w.set3Short(1, 2, 3) is None, w.asShort3(), w.set3Int(1, 2, 3) is None, w.asInt3())
print(w.set3Float(1, 2, 3) is None, w.asFloat3(), w.set3Double(1, 2, 3) is None, w.asDouble3())
print(w.set4Double(1, 2, 3, 4) is None, w.asDouble4())
m = om.MMatrix([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 9, 8, 7, 1])
print(w.setMMatrix(m) is None, w.asMatrix()(3, 0), w.setMFloatMatrix(m) is None, w.asFloatMatrix()(3, 0))
print(w.setMVector(om.MVector(1, 2, 3)) is None, tuple(w.asVector()), w.setMFloatVector(om.MFloatVector(4, 5, 6)) is None, tuple(w.asFloatVector()))
print(w.setMAngle(om.MAngle(45, om.MAngle.kDegrees)) is None, round(w.asAngle().asDegrees(), 4))
print(w.setMDistance(om.MDistance(3, om.MDistance.kCentimeters)) is None, round(w.asDistance().asCentimeters(), 4))
print(w.setMTime(om.MTime(5)) is None, w.asTime().value)
print(w.setGenericBool(True, True) is None, w.asGenericBool(), w.asGenericChar(), w.asGenericShort(), w.asGenericInt(), w.asGenericInt64())
print(w.setGenericFloat(2.5, True) is None, w.asGenericFloat(), w.setGenericDouble(3.5, True) is None, w.asGenericDouble())
src = block.inputValue("n"); dst = block.outputValue("i"); print(dst.copy(src) is None, dst.asDouble(), dst.copyWritable(src) is None, dst.asDouble(), dst.assign(src) is None, dst.asDouble())
print(src.setClean() is None)
arr = block.inputArrayValue("arr")
print(arr.elementCount(), arr.elementIndex())
print(arr.inputValue().asDouble())
arr.jumpToArrayElement(1); print(arr.elementIndex(), arr.inputValue().asDouble())
arr.jumpToLogicalElement(0); print(arr.elementIndex(), arr.next(), arr.elementIndex(), arr.next(), arr.isDone())
b = arr.builder(); print(b.elementCount(), len(b))
b.removeElement(0); print(b.elementCount())
e5 = b.addElement(5); e5.setDouble(7.5)
b.growArray(3); b.setGrowSize(2)
e7 = b.addLast(); e7.setDouble(8.5)
print(b.elementCount())
print(arr.set(b) is arr, arr.elementCount(), arr.setAllClean() is None, arr.setClean() is None)
arr.jumpToElement(5); print(arr.inputValue().asDouble())
arr.jumpToElement(7); print(arr.inputValue().asDouble())
print(arr.inputArrayValue().elementCount(), arr.outputArrayValue().elementCount())
print(arr.addElement(9).asDouble(), arr.elementCount())
attr = om.MFnNumericAttribute().create("weights", "wht", om.MFnNumericData.kFloat, 0.0)
sb = om.MArrayDataBuilder(attr, 3); print(sb.elementCount(), len(sb))
named = om.MArrayDataBuilder("weights", 2); print(named.elementCount())
e = sb.addElementArray(4); print(sb.elementCount(), e.elementCount())
"#,
        &[
            "MDataBlock MDataHandle MArrayDataHandle MArrayDataBuilder",
            "2.5 2.5 2 True True True True 0",
            "2.5 2.5 2.5",
            "(2, 0) (2, 0) (2, 0) (2.5, 0.0) (2.5, 0.0)",
            "(2, 0, 0) (2, 0, 0) (2, 0, 0) (2.5, 0.0, 0.0) (2.5, 0.0, 0.0) (2.5, 0.0, 0.0, 0.0)",
            "(2.5, 0.0, 0.0) (2.5, 0.0, 0.0) 1.0 1.0",
            "True [] 0 n",
            "True True True",
            "True True",
            "True hi",
            "True (1.0, 2.0, 3.0) (1.0, 2.0, 3.0)",
            "True 4.0 5.0 6.0",
            "False True True False",
            "True aztek.OpenAztek",
            "True 8.0 False",
            "True 3.5 3.5",
            "True (1.0, 2.0)",
            "True (1.0, 2.0, 3.0)",
            "True (1.0, 2.0, 3.0, 4.0)",
            "True 9.0 True True True x",
            "True False True 65 True 2 True True 4",
            "True 1.5 True abc",
            "True (1, 2) True (1, 2)",
            "True (1.0, 2.0) True (1.0, 2.0)",
            "True (1, 2, 3) True (1, 2, 3)",
            "True (1.0, 2.0, 3.0) True (1.0, 2.0, 3.0)",
            "True (1.0, 2.0, 3.0, 4.0)",
            "True 9.0 True 9.0",
            "True (1.0, 2.0, 3.0) True (4.0, 5.0, 6.0)",
            "True 45.0",
            "True 3.0",
            "True 5.0",
            "True True 1 1 1 1",
            "True 2.5 True 3.5",
            "True 3.5 True 3.5 True 3.5",
            "True",
            "2 0",
            "1.0",
            "2 3.0",
            "0 True 2 False False",
            "2 2",
            "1",
            "3",
            "True 3 True True",
            "7.5",
            "8.5",
            "0 0",
            "0.0 4",
            "3 3",
            "2",
            "4 0",
        ],
    );
}
