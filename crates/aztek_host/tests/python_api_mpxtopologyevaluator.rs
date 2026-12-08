//! maya.OpenMayaMPx.MPxTopologyEvaluator: the active flag and the topology evaluation hooks.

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
fn python_api_mpxtopologyevaluator() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as ompx
ev = ompx.MPxTopologyEvaluator()
print(ev.className(), ev.active(), ev.makeTopology(None), ev.preMakeTopology(None), ev.postMakeTopology(None))
ret = om.MScriptUtil(); ret.createFromInt(-1); p = ret.asIntPtr()
ev.setActive(True, p)
print(om.MScriptUtil.getInt(p), ev.active())
ev.setActive(False)
print(ev.active())
node = om.MEvaluationNode()
print(ev.markIfSupported(node), ev.markIfSupported(None), ev.markIfSupported(3))

class Evaluator(ompx.MPxTopologyEvaluator):
    def makeTopology(self, cluster):
        return cluster == "ready"
    def preMakeTopology(self, graph):
        self.seen = graph
    def postMakeTopology(self, graph):
        self.after = graph

made = Evaluator()
made.preMakeTopology("graph")
made.postMakeTopology("after")
print(made.makeTopology("ready"), made.makeTopology("no"), made.seen, made.after, made.active())
"#,
        &[
            "MPxTopologyEvaluator False False None None",
            "0 True",
            "False",
            "True True False",
            "True False graph after False",
        ],
    );
}
