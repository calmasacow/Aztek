//! The Python API 1.0 MEvaluationManager: the host's evaluation mode and the absent graph-construction window.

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
fn python_api_mevaluationmanager() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
cmds.evaluationManager(mode="off")
ctx = om.MDGContext()
print(om.MEvaluationManager.graphConstructionActive())
print(om.MEvaluationManager.evaluationManagerActive(ctx))
print(om.MEvaluationManager.evaluationInExecution(ctx))
cmds.evaluationManager(mode="serial")
print(om.MEvaluationManager.evaluationManagerActive(ctx))
print(om.MEvaluationManager.evaluationInExecution(ctx))
cmds.evaluationManager(mode="off")
print(om.MEvaluationManager.evaluationManagerActive(ctx))
print(om.MEvaluationManager.className())
names = ["graphConstructionActive", "evaluationManagerActive", "evaluationInExecution"]
print(all(callable(getattr(om.MEvaluationManager, n)) for n in names))
print("COUNT", len([n for n in dir(om.MEvaluationManager) if not n.startswith("_")]))
"#,
        &[
            "False",
            "False",
            "False",
            "True",
            "False",
            "False",
            "MEvaluationManager",
            "True",
            "COUNT 4",
        ],
    );
}
