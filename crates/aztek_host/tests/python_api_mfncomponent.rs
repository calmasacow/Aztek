//! maya.OpenMaya.MFnComponent: a component's completeness and the weights it keeps per element.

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

fn complete_and_weights() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
class W:
    def influence(self):
        return 0.25
    def seam(self):
        return 0.5

single = om.MFnSingleIndexedComponent()
comp = single.create(om.MFn.kMeshVertComponent)
single.addElements([0, 1, 5])
fn = om.MFnComponent(comp)
print(fn.elementCount(), fn.hasWeights(), fn.isComplete(), fn.isEmpty())
try:
    fn.weight(0)
except RuntimeError as e:
    print(type(e).__name__, "Object" in str(e))

print(fn.setWeight(1, W()) is None, fn.hasWeights())
w = fn.weight(1)
print(w.className(), round(w.influence(), 3), round(w.seam(), 3))
print(fn.setWeight(0, (0.5, 0.25)) is None, round(fn.weight(0).influence(), 3), round(fn.weight(0).seam(), 3))
w.setInfluence(0.75); w.setSeam(0.125)
print(round(w.influence(), 3), round(w.seam(), 3))
try:
    fn.setWeight(9, W())
except RuntimeError as e:
    print(type(e).__name__, "range" in str(e))
try:
    fn.weight(9)
except RuntimeError as e:
    print(type(e).__name__)

print(fn.setWeights([0.125, 0.75]) is None, [round(fn.weight(i).influence(), 3) for i in range(3)])
print([round(fn.weight(i).seam(), 3) for i in range(3)])

print(fn.setComplete() is None, fn.isComplete())
print(fn.setComplete(False) is None, fn.isComplete())

other = om.MFnComponent(comp)
print(other.hasWeights(), round(other.weight(2).influence(), 3), other.isComplete())
print(fn.componentType() == om.MFn.kMeshVertComponent, fn.type() == om.MFn.kMeshVertComponent, fn.isEqual(other.object()))
"#,
        &[
            "3 False False False",
            "RuntimeError True",
            "True True",
            "MWeight 0.25 0.5",
            "True 0.5 0.25",
            "0.75 0.125",
            "RuntimeError True",
            "RuntimeError",
            "True [0.125, 0.125, 0.125]",
            "[0.75, 0.75, 0.75]",
            "True True",
            "True False",
            "True 0.125 False",
            "True True True",
        ],
    );
}

#[test]
fn component_members() {
    complete_and_weights();
}
