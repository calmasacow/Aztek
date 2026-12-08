//! maya.OpenMayaMPx.MPxGeometryData: the plug-in geometry base, its matrix and its empty defaults.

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
fn python_api_mpxgeometrydata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx

class WireData(ompx.MPxGeometryData):
    def copy(self, src):
        self.setMatrix(src.matrix())
    def typeId(self):
        return om.MTypeId(0x81111)
    def name(self):
        return "wireData"

d = WireData()
print(isinstance(d, ompx.MPxData), isinstance(d, ompx.MPxGeometryData), d.name(), d.typeId().id() == 0x81111)
print(d.matrix().isEquivalent(om.MMatrix()), d.iterator(om.MObjectArray(), om.MObject(), False) is None)
print(d.iterator(om.MObjectArray(), om.MObject(), True, True) is None)
print(d.updateCompleteVertexGroup(om.MObject()), d.deleteComponent(om.MObjectArray()))
print(d.deleteComponentsFromGroups(om.MObjectArray(), om.MIntArray(), om.MObjectArray()))
m = om.MMatrix()
m.setElement(3, 0, 4.0)
m.setElement(3, 1, 5.0)
d.setMatrix(m)
print(round(d.matrix().getElement(3, 0), 1), round(d.matrix().getElement(3, 1), 1))
out = om.MMatrix()
print(d.matrix(out), round(out.getElement(3, 0), 1))
other = WireData()
print(other.matrix().isEquivalent(om.MMatrix()), other.smartCopy(d), round(other.matrix().getElement(3, 1), 1))
print(other.smartCopy("not geometry"))
print(d.smartCopy(other), round(d.matrix().getElement(3, 0), 1))
base = ompx.MPxGeometryData()
for call in (lambda: base.copy(d), lambda: base.typeId(), lambda: base.name()):
    try:
        call()
        print("no error")
    except RuntimeError as exc:
        print(str(exc))
"#,
        &[
            "True True wireData True",
            "True True",
            "True",
            "False False",
            "False",
            "4.0 5.0",
            "True 4.0",
            "True True 5.0",
            "False",
            "True 4.0",
            "(kNotImplemented): MPxData.copy must be implemented by the data class",
            "(kNotImplemented): MPxData.typeId must be implemented by the data class",
            "(kNotImplemented): MPxData.name must be implemented by the data class",
        ],
    );
}
