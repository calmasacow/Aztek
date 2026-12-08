//! maya.OpenMaya.MFnSingleIndexedComponent: the largest element index a component covers.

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

fn element_max() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
c = om.MFnSingleIndexedComponent()
comp = c.create(om.MFn.kMeshVertComponent)
print(c.elementMax())
c.addElement(4)
print(c.elementMax(), c.element(0))
c.addElements([2, 9, 3])
print(c.elementMax(), list(c.getElements()))

whole = om.MFnSingleIndexedComponent()
whole.create(om.MFn.kMeshVertComponent)
whole.setCompleteData(4)
print(whole.elementMax(), list(whole.getElements()))
"#,
        &["0", "5 4", "10 [4, 2, 9, 3]", "4 [0, 1, 2, 3]"],
    );
}

#[test]
fn single_indexed_element_max() {
    element_max();
}
