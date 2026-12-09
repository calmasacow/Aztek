//! The Python API 1.0 MEvaluationGraph: the context, root and owner of an evaluation graph.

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
fn python_api_mevaluationgraph() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

g = om.MEvaluationGraph()
print(g.partialEvaluation(), type(g.rootNode()).__name__, g.rootNode().parentCount())
ctx = g.context()
print(type(ctx).__name__, ctx.isCurrent())
owner = om.MEvaluationGraph.ownerGraph(om.MEvaluationNode())
print(owner.partialEvaluation(), owner.rootNode().parentCount())
u = om.MScriptUtil()
u.createFromInt(0)
p = u.asIntPtr()
print(g.context(p) is not None)
print(om.MEvaluationGraph.className())
"#,
        &[
            "False MEvaluationNode 0",
            "MDGContext True",
            "False 0",
            "True",
            "MEvaluationGraph",
        ],
    );
}
