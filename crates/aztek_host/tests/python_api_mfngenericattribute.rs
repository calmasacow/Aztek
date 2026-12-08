//! The Python API 1.0 MFnGenericAttribute: the accepted data types, numeric types and type ids, adding and
//! removing them, the refused values, and the 2.0 spellings on the same set.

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
fn python_api_mfngenericattribute() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnGenericAttribute()
obj = fn.create("generic", "gen")
print(om.MFnAttribute(obj).name(), om.MFnAttribute(obj).shortName())
print(fn.addDataAccept(om.MFnData.kMesh) is None, fn.addNumericDataAccept(om.MFnNumericData.kFloat) is None, fn.addAccept(om.MTypeId(0x58000001)) is None)
try:
    fn.addDataAccept(om.MFnData.kMesh)
    print("no failure")
except RuntimeError:
    print("duplicate data refused")
try:
    fn.addNumericDataAccept(om.MFnNumericData.kFloat)
    print("no failure")
except RuntimeError:
    print("duplicate numeric refused")
try:
    fn.addAccept(om.MTypeId(0x58000001))
    print("no failure")
except RuntimeError:
    print("duplicate id refused")
print(fn.removeDataAccept(om.MFnData.kMesh) is None, fn.removeNumericDataAccept(om.MFnNumericData.kFloat) is None, fn.removeAccept(om.MTypeId(0x58000001)) is None)
try:
    fn.removeDataAccept(om.MFnData.kMesh)
    print("no failure")
except RuntimeError:
    print("missing data refused")
try:
    fn.removeNumericDataAccept(om.MFnNumericData.kFloat)
    print("no failure")
except RuntimeError:
    print("missing numeric refused")
try:
    fn.removeAccept(om.MTypeId(0x58000001))
    print("no failure")
except RuntimeError:
    print("missing id refused")
print(fn.addDataAccept(om.MFnData.kString) is None, fn.addDataAccept(om.MFnData.kMesh) is None)
print(fn.removeDataAccept(om.MFnData.kString) is None, fn.addNumericDataAccept(om.MFnNumericData.k3Double) is None)
print(fn.addAccept(om.MTypeId(0x58000002)) is None, fn.removeAccept(om.MTypeId(0x58000002)) is None)
try:
    fn.addDataAccept(999)
    print("no failure")
except RuntimeError:
    print("data type refused")
try:
    fn.addNumericDataAccept(999)
    print("no failure")
except RuntimeError:
    print("numeric type refused")
try:
    fn.removeAccept(om.MTypeId(0x58000009))
    print("no failure")
except RuntimeError:
    print("unknown id refused")
print(fn.addDataType(om.MFnData.kStringArray) is fn, fn.addNumericType(om.MFnNumericData.kDouble) is fn, fn.addTypeId(om.MTypeId(0x58000003)) is fn)
print(fn.addUnitType(om.MTime.kSeconds) is fn)
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); bo = om.MObject(); sel.getDependNode(0, bo)
om.MFnDependencyNode(bo).addAttribute(obj)
print(cmds.attributeQuery("generic", node="box", exists=True), om.MFnAttribute(obj).name())
"#,
        &[
            "generic gen",
            "True True True",
            "duplicate data refused",
            "duplicate numeric refused",
            "duplicate id refused",
            "True True True",
            "missing data refused",
            "missing numeric refused",
            "missing id refused",
            "True True",
            "True True",
            "True True",
            "data type refused",
            "numeric type refused",
            "unknown id refused",
            "True True True",
            "True",
            "True generic",
        ],
    );
}
