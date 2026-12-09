//! The point light function set: creation, type and parented creation.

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
fn python_api_mfnpointlight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
f = om.MFnPointLight()
o = f.create()
print(f.type() == om.MFn.kPointLight, om.MFnDependencyNode(o).typeName(), str(om.MFnDependencyNode(o).name()).startswith("pointLight"))
f2 = om.MFnPointLight(o)
print(f2.type() == om.MFn.kPointLight, f2.className())
cmds.polyCube(n="parent")
sel = om.MSelectionList()
sel.add("parent")
parent = om.MObject()
sel.getDependNode(0, parent)
o2 = f.create(parent, True, False)
print(om.MFnDependencyNode(o2).typeName(), om.MFnDependencyNode(om.MFnDagNode(o2).parent(0)).name())
o3 = f.create(parent, True)
print(om.MFnDependencyNode(o3).typeName())
"#,
        &["True pointLight True","True MFnPointLight","pointLight parent","pointLight"],
    );
}
