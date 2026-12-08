//! maya.OpenMaya.MFnUint64SingleIndexedComponent: 64-bit element ids, the created component and its complete range.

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
fn python_api_mfnuint64singleindexedcomponent() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
c = om.MFnUint64SingleIndexedComponent()
obj = c.create(om.MFn.kMeshVertComponent)
print(c.type() == om.MFn.kMeshVertComponent, obj.hasFn(om.MFn.kMeshVertComponent), c.object().hasFn(om.MFn.kMeshVertComponent))
print(c.addElement(4294967298).statusCode())
more = om.MUint64Array()
more.append(7)
more.append(9)
print(c.addElements(more).statusCode())
print(c.element(0), c.element(2), c.element(9))
out = om.MUint64Array()
print(c.getElements(out).statusCode(), list(out))
u = om.MScriptUtil(); p = u.asIntPtr()
print(c.getCompleteData(p).statusCode(), om.MScriptUtil.getInt(p))
print(c.setCompleteData(4).statusCode(), c.getCompleteData(), c.element(3))
again = om.MFnUint64SingleIndexedComponent(obj)
print(again.type() == om.MFn.kMeshVertComponent, again.element(1), again.hasObj(obj))
print(om.MFnUint64SingleIndexedComponent.className())
bad = om.MStatus(om.MStatus.kSuccess)
print(c.element(99, bad), bad.statusCode() != 0)
empty = om.MFnUint64SingleIndexedComponent()
print(empty.type() == om.MFn.kInvalid)
"#,
        &[
            "True True True",
            "0",
            "0",
            "4294967298 9 0",
            "0 [4294967298, 7, 9]",
            "0 3",
            "0 4 3",
            "True 1 True",
            "MFnUint64SingleIndexedComponent",
            "0 True",
            "True",
        ],
    );
}
