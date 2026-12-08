//! The Python API 1.0 argument database: a command argument as a selection list.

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

fn command_arguments() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="box")
cmds.polySphere(n="ball")
syntax = om.MSyntax()
syntax.addArg(om.MSyntax.kString)
syntax.addArg(om.MSyntax.kString)
args = om.MArgList(["box", "ball"])
db = om.MArgDatabase(syntax, args)
got = db.getCommandArgument(0)
print(type(got).__name__, type(got).__module__, got.length(), got.getSelectionStrings())
filled = om.MSelectionList()
print(db.getCommandArgument(1, filled) is None, filled.length(), filled.getSelectionStrings())
print(db.getCommandArgument(0).hasItem("box"))
try:
    db.getCommandArgument(2)
except RuntimeError:
    print("range")
"#,
        &[
            "MSelectionList aztek.OpenAztek 1 ['box']",
            "True 1 ['ball']",
            "True",
            "range",
        ],
    );
}

fn run() {
    command_arguments();
}

#[test]
fn python_api_margdatabase() {
    run();
}
