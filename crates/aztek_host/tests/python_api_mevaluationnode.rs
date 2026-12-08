//! The Python API 1.0 MEvaluationNode: the empty evaluation-node placeholder and its iterator.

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
fn python_api_mevaluationnode() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
n = om.MEvaluationNode()
print(n.className(), n.parentCount(), n.childCount())
print(n.parent(0).parentCount(), n.child(3).childCount(), type(n.parent(0)).__name__)
print(n.connect(om.MEvaluationNode()) is None)
attr = om.MObject()
print(n.dirtyPlugExists(attr), n.skippingEvaluation(attr))
print(n.dirtyPlug(attr).isNull(), n.dependencyNode().isNull(), n.datablock() is not None)
print(n.skipEvaluation(attr, True) is None, n.skipEvaluation(attr) is None)
it = n.iterator()
print(it.className(), it.isDone(), it.plug().isNull())
print(it.reset() is None, it.next() is None, it.isDone())
print(om.MEvaluationNode.className(), om.MEvaluationNodeIterator.className())
"#,
        &[
            "MEvaluationNode 0 0",
            "0 0 MEvaluationNode",
            "True",
            "False False",
            "True True True",
            "True True",
            "MEvaluationNodeIterator True True",
            "True True True",
            "MEvaluationNode MEvaluationNodeIterator",
        ],
    );
}
