//! maya.OpenMaya.MFnDoubleIndexedComponent: the complete surface data and its element list.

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

fn complete_data() {
    expect(
        r#"
import maya.OpenMaya as om
fn = om.MFnDoubleIndexedComponent()
obj = fn.create(om.MFn.kSurfaceCVComponent)
print(fn.isComplete(), fn.getCompleteData(), fn.elementCount())
fn.addElement(1, 3)
print(fn.isComplete(), fn.getElement(0), fn.elementCount())
fn.addElements([2, 4], [5, 6])
print(fn.getElements()[0], fn.getElements()[1], fn.elementCount())
print(fn.setCompleteData(3, 4) is fn, fn.isComplete(), fn.elementCount(), fn.getCompleteData())
us, vs = fn.getElements()
print(list(us), list(vs))
u = om.MScriptUtil(); u.createFromInt(-1)
v = om.MScriptUtil(); v.createFromInt(-1)
print(fn.getCompleteData(u.asIntPtr(), v.asIntPtr()), om.MScriptUtil.getInt(u.asIntPtr()), om.MScriptUtil.getInt(v.asIntPtr()))
print(om.MFnDoubleIndexedComponent(obj).getCompleteData())
print(om.MFnDoubleIndexedComponent(obj).isComplete())
empty = om.MFnDoubleIndexedComponent(); empty.create(om.MFn.kSurfaceCVComponent)
empty.setCompleteData(0, 0)
print(empty.isComplete(), empty.elementCount(), empty.getCompleteData())
"#,
        &[
            "False (0, 0) 0",
            "False (1, 3) 1",
            "[1, 2, 4] [3, 5, 6] 3",
            "True True 12 (3, 4)",
            "[0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2] [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]",
            "None 3 4",
            "(3, 4)",
            "True",
            "True 0 (0, 0)",
        ],
    );
}

#[test]
fn python_api_mfndoubleindexedcomponent() {
    aztek_init();
    complete_data();
}
