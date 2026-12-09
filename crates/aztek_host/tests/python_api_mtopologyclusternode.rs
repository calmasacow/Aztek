//! The Python API 1.0 MTopologyClusterNode: the evaluator, owner graph and object, and their status.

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
fn python_api_mtopologyclusternode() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

print(om.MTopologyClusterNode.className())
node = om.MTopologyClusterNode()
print(node.asMObject().isNull(), node.ownerGraph().className())
ev = node.evaluator()
print(type(ev).__name__, ev.className(), ev.active())
st = om.MStatus()
obj = node.asMObject(st)
print(obj.isNull(), st.error())
st = om.MStatus()
graph = node.ownerGraph(st)
print(graph.className(), st.error(), graph.partialEvaluation())
st = om.MStatus()
none = node.evaluator(st)
print(none.className(), st.error())
print("COUNT", len([n for n in dir(om.MTopologyClusterNode) if not n.startswith("_")]))
"#,
        &[
            "MTopologyClusterNode",
            "True MEvaluationGraph",
            "MPxTopologyEvaluator MPxTopologyEvaluator False",
            "True False",
            "MEvaluationGraph False False",
            "MPxTopologyEvaluator False",
            "COUNT 4",
        ],
    );
}
