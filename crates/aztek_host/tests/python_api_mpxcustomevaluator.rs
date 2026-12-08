//! maya.OpenMayaMPx.MPxCustomEvaluator: the evaluator's state, its consolidation choice and the graph and cluster
//! calls, which have no evaluation manager to work against here.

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
fn python_api_mpxcustomevaluator() {
    aztek_init();
    expect("import maya.OpenMayaMPx as ompx\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
print(ompx.MPxCustomEvaluator.className())
ev = ompx.MPxCustomEvaluator()
print(ev.active(), ev.ready(), ev.consolidation())
print(ev.active() is False, ev.ready() is False)
ev.setActive(True)
ev.setReady(True)
ev.setConsolidation(ompx.MPxCustomEvaluator.kConsolidateFlood)
print(ev.active(), ev.ready(), ev.consolidation())
ev.setConsolidation(ompx.MPxCustomEvaluator.kConsolidateSubgraph)
print(ev.consolidation() == ompx.MPxCustomEvaluator.kConsolidateSubgraph)
print(ompx.MPxCustomEvaluator.kConsolidateNone, ompx.MPxCustomEvaluator.kConsolidateSubgraph, ompx.MPxCustomEvaluator.kConsolidateFlood)
try:
    ev.setConsolidation(99)
    print("accepted")
except RuntimeError as e:
    print("refused", "consolidation" in str(e))
print(ev.markIfSupported(None), ev.wantPruneExecution())
print(ev.preEvaluate(None), ev.postEvaluate(None))
print(ev.clusterInitialize(None), ev.clusterReady(None))
print(ev.clusterTerminate(None), ev.clusterEvaluate(None))
print(ev.pruneExecution(None))
print(hasattr(ev, "setConsolidation"), len([n for n in "active setActive ready setReady consolidation setConsolidation markIfSupported preEvaluate postEvaluate clusterInitialize clusterReady clusterTerminate clusterEvaluate wantPruneExecution pruneExecution className".split() if hasattr(ev, n)]))
"#,
        &[
            "MPxCustomEvaluator",
            "False False 0",
            "True True",
            "True True 2",
            "True",
            "0 1 2",
            "refused True",
            "False False",
            "None None",
            "False False",
            "None None",
            "False",
            "True 16",
        ],
    );
    // A derived evaluator's overrides are what a caller sees.
    expect(
        r#"
class Eval(ompx.MPxCustomEvaluator):
    def markIfSupported(self, node):
        return True
    def clusterReady(self, cluster):
        return True
    def wantPruneExecution(self):
        return True
    def pruneExecution(self, cluster):
        return True
e = Eval()
print(e.markIfSupported(None), e.clusterReady(None), e.wantPruneExecution(), e.pruneExecution(None))
print(e.active(), e.consolidation() == ompx.MPxCustomEvaluator.kConsolidateNone)
"#,
        &[
            "True True True True",
            "False True",
        ],
    );
}
