//! The Python API 1.0 representation plug-in base: its name and type, activation, and the base's defaults.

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
fn python_api_mpxrepresentation() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMayaMPx as mpx
cmds.newScene()

class MyRepresentation(mpx.MPxRepresentation):
    def __init__(self, assembly, name):
        mpx.MPxRepresentation.__init__(self, assembly, name)
    def activate(self):
        return True
    def getType(self):
        return "mayaAscii"

assembly = mpx.MPxAssembly()
r = MyRepresentation(assembly, "main")
print(r.getName(), r.getType(), r.canApplyEdits(), r.inactivate(), r.getAssembly() is assembly)
print(r.activate(), r.getExternalContent(None) is None, r.setExternalContent(None) is None)
print(MyRepresentation(assembly, 7).getName())
base = mpx.MPxRepresentation(assembly, "plain")
print(base.getName(), base.canApplyEdits(), base.inactivate())
try:
    base.activate()
    print("no failure")
except RuntimeError as e:
    print("implemented" in str(e).lower())
try:
    base.getType()
    print("no failure")
except RuntimeError as e:
    print("implemented" in str(e).lower())
try:
    mpx.MPxRepresentation("not an assembly", "x")
    print("no failure")
except RuntimeError as e:
    print("assembly" in str(e).lower())
"#,
        &[
            "main mayaAscii False False True",
            "True True True",
            "7",
            "plain False False",
            "True",
            "True",
            "True",
        ],
    );
}
