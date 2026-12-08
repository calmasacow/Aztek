//! maya.OpenMaya.MFnTripleIndexedComponent: three indices per element and its complete range.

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
fn python_api_mfntripleindexedcomponent() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
fn = om.MFnTripleIndexedComponent()
obj = fn.create(om.MFn.kMeshVtxFaceComponent)
print(om.MFnTripleIndexedComponent.className(), fn.elementCount(), fn.isEmpty(), fn.isComplete())
fn.addElement(1, 2, 3)
fn.addElements([4, 5], [6, 7], [8, 9])
print(fn.elementCount(), fn.getElement(0))
s = om.MIntArray(); t = om.MIntArray(); u = om.MIntArray()
print(fn.getElements(s, t, u), list(s), list(t), list(u))
g = fn.getElements()
print(list(g[0]), list(g[1]), list(g[2]))
print(fn.setCompleteData(2, 2, 2) is fn, fn.isComplete(), fn.elementCount(), fn.getCompleteData())
a = om.MScriptUtil(); a.createFromInt(-1); pa = a.asIntPtr()
b = om.MScriptUtil(); b.createFromInt(-1); pb = b.asIntPtr()
c = om.MScriptUtil(); c.createFromInt(-1); pc = c.asIntPtr()
print(fn.getCompleteData(pa, pb, pc), om.MScriptUtil.getInt(pa), om.MScriptUtil.getInt(pb), om.MScriptUtil.getInt(pc))
x = om.MScriptUtil(); x.createFromInt(-1); px = x.asIntPtr()
y = om.MScriptUtil(); y.createFromInt(-1); py = y.asIntPtr()
z = om.MScriptUtil(); z.createFromInt(-1); pz = z.asIntPtr()
print(fn.getElement(1, px, py, pz), om.MScriptUtil.getInt(px), om.MScriptUtil.getInt(py), om.MScriptUtil.getInt(pz))
again = om.MFnTripleIndexedComponent(obj)
print(again.elementCount(), again.getCompleteData())
empty = om.MFnTripleIndexedComponent(); empty.create(om.MFn.kMeshVtxFaceComponent)
empty.setCompleteData(0, 0, 0)
print(empty.isComplete(), empty.elementCount(), empty.getCompleteData())
"#,
        &[
            "MFnTripleIndexedComponent 0 True False",
            "3 (1, 2, 3)",
            "None [1, 4, 5] [2, 6, 7] [3, 8, 9]",
            "[1, 4, 5] [2, 6, 7] [3, 8, 9]",
            "True True 8 (2, 2, 2)",
            "None 2 2 2",
            "None 0 0 1",
            "8 (2, 2, 2)",
            "True 0 (0, 0, 0)",
        ],
    );
}
