//! The Python API 1.0 MNodeClass: a type's id, name, classification, attributes and extension attributes.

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
fn python_api_mnodeclass() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

cls = om.MNodeClass("transform")
print(cls.className(), cls.typeName(), cls.typeId().id(), repr(cls.pluginName()))
print(cls.classification())
print(cls.hasAttribute("translate"), cls.hasAttribute("noSuchAttribute"))
print(cls.attribute("translate").isNull(), cls.attribute("tx").isNull())
count = cls.attributeCount()
attrs = om.MObjectArray()
print(cls.getAttributes(attrs) is None, attrs.length() == count, count > 0)
print(om.MFnAttribute(cls.attribute("translate")).name(), om.MFnAttribute(cls.attribute("tx")).shortName())
print(cls.attribute(0).isNull())
cls.addToClassification("drawdb/test")
print(cls.classification())
cls.addToClassification("test2")
cls.removeFromClassification("drawdb/test")
print(cls.classification())

attr = om.MFnNumericAttribute().create("batchMass", "bms", om.MFnNumericData.kDouble, 0.0)
head = om.MNodeClass("transform")
print(head.hasAttribute("batchMass"))
print(head.addExtensionAttribute(attr) is None, om.MNodeClass("transform").hasAttribute("batchMass"))
cmds.polyCube(n="box")
print(cmds.attributeQuery("batchMass", node="box", exists=True))
print(head.removeExtensionAttribute(attr) is None, om.MNodeClass("transform").hasAttribute("batchMass"))
print(om.MNodeClass("transform").attributeCount() == count)

try:
    om.MNodeClass("noSuchNodeType")
    print("accepted")
except RuntimeError:
    print("unknown type")
"#,
        &[
            "MNodeClass transform 0 ''",
            "drawdb/geometry/transform",
            "True False",
            "False False",
            "True True True",
            "translate tx",
            "False",
            "drawdb/geometry/transform:drawdb/test",
            "drawdb/geometry/transform:test2",
            "False",
            "True True",
            "True",
            "True False",
            "True",
            "unknown type",
        ],
    );
}
