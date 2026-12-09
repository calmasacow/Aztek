//! The evaluation cluster handle: scheduling, object view and the host's documented failures.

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
fn python_api_mcustomevaluatorclusternode() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
c = om.MCustomEvaluatorClusterNode()
print(c.className(), c.kSerial, c.kGloballySerial, c.kUntrusted, c.kLast)
print(c.schedulingType() == c.kSerial, isinstance(c.asMObject(), om.MObject))
print(c.evaluate() is None)
n = om.MEvaluationNode()
print(c.evaluateNode(n) is None)
try:
    c.evaluateNode(object())
except RuntimeError as e:
    print("MEvaluationNode" in str(e))
for call in (c.evaluator, c.ownerGraph):
    try:
        call()
        print("no failure")
    except RuntimeError as e:
        print("no " in str(e).lower())
status = om.MStatus(om.MStatus.kSuccess)
try:
    c.evaluator(status)
except RuntimeError:
    pass
print(status.statusCode() == om.MStatus.kFailure)
"#,
        &["MCustomEvaluatorClusterNode 0 1 2 3","True True","True","True","True","True","True","True"],
    );
}
