//! The Python API 1.0 MFnExpression: creating, reading and editing expression nodes.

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
fn python_api_mfnexpression() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.file(new=True, force=True)
cmds.spaceLocator(n="loc")
sel = om.MSelectionList(); sel.add("loc")
node = om.MObject(); sel.getDependNode(0, node)
fn = om.MFnExpression()
made = fn.create("loc.translateX = 7;", node)
print(fn.type() == om.MFn.kExpression, made.apiType() == om.MFn.kExpression, "7" in fn.expression())
print(fn.unitConversion(), om.MFnExpression.kAll, om.MFnExpression.kNone, om.MFnExpression.kAngularOnly)
r = om.MDoubleArray(); print(fn.evaluate(r) is None, len(r), r[0])
print(fn.setExpression("loc.translateY = 3; loc.translateZ = 5;") is None, "translateY" in fn.expression())
r2 = om.MDoubleArray(); print(fn.evaluate(r2) is None, len(r2), r2[0], r2[1])
print(fn.setAnimated(False) is None, fn.isAnimated())
print(fn.setAnimated(True) is None, fn.isAnimated())
print(fn.setUnitConversion(om.MFnExpression.kNone) is None, fn.unitConversion() == om.MFnExpression.kNone)
out = om.MObject(); print(fn.getDefaultObject(out) is None, out.isNull(), out.apiType() == om.MFn.kTransform)
print(fn.setDefaultObject(node) is None)
text = om.MString(); print(fn.getExpression(text) is None, "translateZ" in str(text))
again = om.MFnExpression(made); print("translateY" in again.expression())
try:
    om.MFnExpression(om.MObject())
except RuntimeError:
    print("incompatible")
"#,
        &[
            "True True True",
            "0 0 1 2",
            "True 1 7.0",
            "True True",
            "True 2 3.0 5.0",
            "True False",
            "True True",
            "True True",
            "True False True",
            "True",
            "True True",
            "True",
            "incompatible",
        ],
    );
}
