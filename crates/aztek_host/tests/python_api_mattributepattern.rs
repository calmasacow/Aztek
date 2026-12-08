//! The Python API 1.0 MAttributePattern: a named pattern, its root attributes, lookups and the host's pattern list.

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
fn python_api_mattributepattern() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

p = om.MAttributePattern("batchPattern")
print(p.className(), p.name(), p.rootAttrCount())
a = om.MFnNumericAttribute().create("patA", "pa", om.MFnNumericData.kDouble, 0.0)
b = om.MFnNumericAttribute().create("patB", "pb", om.MFnNumericData.kLong, 0)
print(p.addRootAttr(a) is None, p.rootAttrCount(), p.rootAttr(0).isNull())
print(om.MFnAttribute(p.rootAttr(0)).name(), om.MFnAttribute(p.rootAttr(0)).shortName())
print(p.addRootAttr(b) is None, p.rootAttrCount(), om.MFnAttribute(p.rootAttr(1)).name())
copy = om.MAttributePattern(p)
print(copy.name(), copy.rootAttrCount(), copy == p, copy is p)
found = om.MAttributePattern.findPattern("batchPattern")
print(found is p, found.rootAttrCount())
print(om.MAttributePattern.attrPatternCount() >= 1)
print(om.MAttributePattern.attrPattern(999) is None)
print(p.removeRootAttr(0) is None, p.rootAttrCount(), om.MFnAttribute(p.rootAttr(0)).name())
print(p.removeRootAttr(b) is None, p.rootAttrCount())
try:
    p.rootAttr(0)
    print("accepted")
except RuntimeError:
    print("out of range")

cmds.createAttrPatterns(patternDefinition='{"name":"hostPattern","attributes":[{"name":"hostAttr","attributeType":"double"}]}')
host = om.MAttributePattern.findPattern("hostPattern")
print(host is not None, host.name(), host.rootAttrCount())
print(om.MAttributePattern.findPattern("noSuchPattern") is None)
empty = om.MAttributePattern()
print(repr(empty.name()), empty.rootAttrCount())
"#,
        &[
            "MAttributePattern batchPattern 0",
            "True 1 False",
            "patA pa",
            "True 2 patB",
            "batchPattern 2 True False",
            "True 2",
            "True",
            "True",
            "True 1 patB",
            "True 0",
            "out of range",
            "True hostPattern 0",
            "True",
            "'' 0",
        ],
    );
}
