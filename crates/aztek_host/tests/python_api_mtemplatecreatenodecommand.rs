//! The Python API 1.0 MTemplateCreateNodeCommand: doIt makes the template's node, undo removes it and redo remakes it.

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
fn python_api_mtemplatecreatenodecommand() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
base = len(cmds.ls(type="locator"))
cmd = om.MTemplateCreateNodeCommand("locator")
print(isinstance(cmd, om.MTemplateCommand), cmd.isUndoable(), cmd.nodeType)
cmd.doIt([])
print(len(cmds.ls(type="locator")) == base + 1)
cmd.undoIt()
print(len(cmds.ls(type="locator")) == base)
cmd.redoIt()
print(len(cmds.ls(type="locator")) == base + 1)
cmd.undoIt()
print(len(cmds.ls(type="locator")) == base)

empty = om.MTemplateCreateNodeCommand()
empty.doIt([]); empty.undoIt()
print(empty.nodeType == "", len(cmds.ls(type="locator")) == base)
print("COUNT", len([n for n in dir(om.MTemplateCreateNodeCommand) if not n.startswith("_")]))
"#,
        &[
            "True True locator",
            "True",
            "True",
            "True",
            "True",
            "True True",
            "COUNT 26",
        ],
    );
}
